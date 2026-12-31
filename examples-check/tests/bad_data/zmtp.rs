// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! A node that sends anything but the announcement expected, and subscribers that ask for too much.

mod blocks {
    include!(concat!(env!("OUT_DIR"), "/zmtp_hear_about_blocks_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_zmtp::{
            GREETING_BYTES, encode_message, greeting, ready_command, write_frame,
        };
        use std::io::{self, Cursor};

        /// A connection whose other side has said everything already.
        struct Recorded {
            incoming: Cursor<Vec<u8>>,
            sent: Vec<u8>,
        }

        impl Read for Recorded {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.incoming.read(buffer)
            }
        }

        impl Write for Recorded {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.sent.write(bytes)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        fn opening(socket_type: SocketType) -> Vec<u8> {
            [greeting().as_slice(), &ready_command(socket_type)].concat()
        }

        fn announced(first_byte: u8, counter: u32) -> Vec<u8> {
            let mut hash = [0; 32];
            hash[0] = first_byte;
            encode_message(&[TOPIC, &hash, &counter.to_le_bytes()])
        }

        /// What `listen` saw, the first digits of each hash and the messages lost, and how it ended.
        fn heard(incoming: Vec<u8>) -> (Vec<(String, u32)>, Vec<u8>, Result<(), String>) {
            let mut stream = Recorded {
                incoming: Cursor::new(incoming),
                sent: Vec::new(),
            };
            let mut seen = Vec::new();
            let outcome = listen(&mut stream, |block, lost| {
                seen.push((block.to_string()[..2].to_owned(), lost));
            });
            (
                seen,
                stream.sent,
                outcome.map_err(|error| error.to_string()),
            )
        }

        #[test]
        fn passing_lost_messages_are_counted() {
            let mut incoming = opening(SocketType::Pub);
            for (first_byte, counter) in [(0xaa, u32::MAX - 1), (0xbb, u32::MAX), (0xcc, 2)] {
                incoming.extend(announced(first_byte, counter));
            }
            let (seen, _, outcome) = heard(incoming);
            assert_eq!(outcome, Ok(()));
            let expected = [("aa", 0), ("bb", 0), ("cc", 2)];
            assert_eq!(seen, expected.map(|(hash, lost)| (hash.to_owned(), lost)));
        }

        #[test]
        fn passing_a_heartbeat_is_answered() {
            let mut incoming = opening(SocketType::Pub);
            // `PING`, a time to live of two bytes, a context of three.
            write_frame(&mut incoming, FrameKind::Command, b"\x04PING\x00\x00abc");
            incoming.extend(announced(0xaa, 0));
            let (seen, sent, outcome) = heard(incoming);
            assert_eq!((seen.len(), outcome), (1, Ok(())));
            let mut pong = Vec::new();
            write_frame(&mut pong, FrameKind::Command, b"\x04PONGabc");
            assert!(sent.ends_with(&pong));
        }

        #[test]
        fn neutral_messages_of_another_shape_are_passed_over() {
            let mut incoming = opening(SocketType::Pub);
            incoming.extend(encode_message(&[TOPIC]));
            incoming.extend(encode_message(&[TOPIC, &[1; 31], &[0; 4]]));
            incoming.extend(encode_message(&[TOPIC, &[1; 32], &[0; 3]]));
            incoming.extend(encode_message(&[b"hashtx", &[1; 32], &[0; 4]]));
            incoming.extend(announced(0xaa, 0));
            let (seen, _, outcome) = heard(incoming);
            assert_eq!((seen.len(), outcome), (1, Ok(())));
        }

        #[test]
        fn breaking_messages_without_end_and_frames_too_large_are_refused() {
            let mut incoming = opening(SocketType::Pub);
            incoming.extend(encode_message(&[TOPIC, &[1; 32], &[0; 4], b"more"]));
            assert_eq!(heard(incoming).2, Err("a message of too many parts".into()));

            let mut incoming = opening(SocketType::Pub);
            incoming.extend(encode_message(&[TOPIC, &[1; 65]]));
            assert!(heard(incoming).2.is_err());
        }

        #[test]
        fn breaking_another_kind_of_socket_is_refused() {
            assert!(heard(opening(SocketType::Sub)).2.is_err());
            assert!(heard(vec![0; GREETING_BYTES]).2.is_err());
        }

        #[test]
        fn breaking_a_connection_cut_anywhere_announces_no_false_block() {
            let opening = opening(SocketType::Pub);
            let whole = [opening.clone(), announced(0xaa, 0)].concat();
            for end in 0..whole.len() {
                let (seen, _, outcome) = heard(whole[..end].to_vec());
                assert!(seen.is_empty());
                // Between two frames, the node may simply have left.
                assert!(outcome.is_err() || end >= opening.len(), "{end} bytes");
            }
        }
    }
}

mod publisher {
    include!(concat!(env!("OUT_DIR"), "/zmtp_publish_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_zmtp::MinorVersion;

        const PATIENT_TURNS: usize = 500;

        /// Both ends of a connection.
        fn connected() -> (TcpStream, TcpStream) {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let near = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            (near, listener.accept().unwrap().0)
        }

        fn subscriber(publisher: &Publisher) -> FrameReader<TcpStream> {
            let (mut near, far) = connected();
            publisher.accept(far);
            near.set_read_timeout(Some(PATIENCE)).unwrap();
            shake_hands(&mut near, SocketType::Sub).unwrap();
            near.set_read_timeout(Some(LISTENING_TIME)).unwrap();
            FrameReader::new(near, 1024)
        }

        fn ask(reader: &mut FrameReader<TcpStream>, request: &Subscription) {
            let bytes = request.encode(MinorVersion::One);
            reader.stream_mut().write_all(&bytes).unwrap();
        }

        /// The next part received while `publisher` sends both topics again and again.
        fn first_part(publisher: &Publisher, reader: &mut FrameReader<TcpStream>) -> Vec<u8> {
            for _ in 0..PATIENT_TURNS {
                publisher.publish(b"news", b"nothing");
                publisher.publish(b"weather", b"rain");
                match reader.next_frame() {
                    Ok(Some(frame)) => return frame.body.to_vec(),
                    Ok(None) => return b"closed".to_vec(),
                    Err(ReadFrameError::Stream(error)) if is_timeout(&error) => {}
                    Err(error) => return error.to_string().into_bytes(),
                }
            }
            b"nothing came".to_vec()
        }

        #[test]
        fn passing_a_subscriber_gets_only_what_it_asked_for() {
            let publisher = Publisher::default();
            let mut reader = subscriber(&publisher);
            ask(&mut reader, &Subscription::Subscribe(b"wea".to_vec()));
            assert_eq!(first_part(&publisher, &mut reader), b"weather");
        }

        #[test]
        fn breaking_a_subscriber_that_asks_for_too_much_is_left() {
            let publisher = Publisher::default();
            let mut reader = subscriber(&publisher);
            for number in 0..=MOST_PREFIXES {
                ask(&mut reader, &Subscription::Subscribe(vec![1; number]));
            }
            // The empty prefix, asked first, may bring some messages before the end.
            let mut last = Vec::new();
            for _ in 0..PATIENT_TURNS {
                last = first_part(&publisher, &mut reader);
                if last != b"news" && last != b"weather" && last != b"nothing" && last != b"rain" {
                    break;
                }
            }
            assert_ne!(last, b"nothing came");
            assert_ne!(last, b"weather");
        }

        #[test]
        fn neutral_a_subscriber_gone_leaves_the_others_alone() {
            let publisher = Publisher::default();
            let mut stays = subscriber(&publisher);
            drop(subscriber(&publisher));
            ask(&mut stays, &Subscription::Subscribe(b"weather".to_vec()));
            assert_eq!(first_part(&publisher, &mut stays), b"weather");
            for _ in 0..PATIENT_TURNS {
                if publisher.0.lock().unwrap().len() == 1 {
                    return;
                }
                publisher.publish(b"news", b"nothing");
                thread::sleep(LISTENING_TIME);
            }
            assert_eq!(publisher.0.lock().unwrap().len(), 1);
        }
    }
}
