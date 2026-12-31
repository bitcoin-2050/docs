// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Compressed data that is changed, cut, too large, or opened with the wrong dictionary.

mod bytes {
    include!(concat!(env!("OUT_DIR"), "/zstd_bytes_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        #[test]
        fn breaking_a_changed_document_is_never_taken_for_another() {
            let document: String = (0..500).map(|line| format!("line {line}\n")).collect();
            let packed = pack(document.as_bytes());
            for changed in changes(&packed, 1) {
                if let Ok(opened) = unpack(&changed) {
                    assert_eq!(opened, document.as_bytes());
                }
            }
            for cut in cuts(&packed, 1) {
                let refusal = unpack(cut).unwrap_err();
                assert!(
                    matches!(
                        refusal,
                        DecodeError::Truncated { .. } | DecodeError::NoFrame
                    ),
                    "{refusal}"
                );
            }
        }

        /// "What was made without it may open damaged, with no error."
        #[test]
        fn breaking_without_a_checksum_many_changes_are_not_seen() {
            let document: String = (0..500).map(|line| format!("line {line}\n")).collect();
            let options =
                EncoderOptions::default().with_checksum(bitcoin2050_zstd::ChecksumOption::Omitted);
            let packed = compress(document.as_bytes(), &options);
            let not_seen = changes(&packed, 1)
                .filter_map(|changed| unpack(&changed).ok())
                .filter(|opened| opened != document.as_bytes())
                .count();
            assert!(
                not_seen * 5 > packed.len(),
                "{not_seen} of {}",
                packed.len()
            );
        }

        #[test]
        fn neutral_a_document_of_no_byte_comes_back() {
            assert_eq!(unpack(&pack(&[])).unwrap(), []);
        }

        #[test]
        fn breaking_one_byte_above_the_limit_is_refused() {
            let largest = usize::try_from(LARGEST_DOCUMENT_BYTES).unwrap();
            assert_eq!(unpack(&pack(&vec![0; largest])).unwrap().len(), largest);
            let refusal = unpack(&pack(&vec![0; largest + 1])).unwrap_err();
            assert!(matches!(refusal, DecodeError::Limit(_)), "{refusal}");
        }
    }
}

mod files {
    include!(concat!(env!("OUT_DIR"), "/zstd_files_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{TestDirectory, changes, cuts};

        #[test]
        fn breaking_a_damaged_file_leaves_the_restored_one_as_it_was() {
            let directory = TestDirectory::new("zstd-files");
            let [source, packed, restored] =
                ["source", "packed", "restored"].map(|name| directory.path().join(name));
            let content: String = (0..200).map(|line| format!("line {line}\n")).collect();
            fs::write(&source, &content).unwrap();
            pack(&source, &packed).unwrap();
            restore(&packed, &restored).unwrap();
            assert_eq!(fs::read(&restored).unwrap(), content.as_bytes());

            let good = fs::read(&packed).unwrap();
            fs::write(&restored, "from last week").unwrap();
            let bad = changes(&good, 7).chain(cuts(&good, 7).map(<[u8]>::to_vec));
            for bytes in bad {
                fs::write(&packed, bytes).unwrap();
                if restore(&packed, &restored).is_ok() {
                    // A bit that says nothing of the content.
                    assert_eq!(fs::read(&restored).unwrap(), content.as_bytes());
                    fs::write(&restored, "from last week").unwrap();
                }
                assert_eq!(fs::read(&restored).unwrap(), b"from last week");
                assert!(!unfinished_name(&restored).exists());
            }
        }

        /// A file of that name is somebody's, or what a killed program left: it is not written over.
        #[test]
        fn breaking_an_unfinished_file_already_there_is_left_alone() {
            let directory = TestDirectory::new("zstd-unfinished");
            let [source, packed, restored] =
                ["source", "packed", "restored"].map(|name| directory.path().join(name));
            fs::write(&source, "content").unwrap();
            pack(&source, &packed).unwrap();
            let unfinished = unfinished_name(&restored);
            fs::write(&unfinished, "not yours").unwrap();
            let error = restore(&packed, &restored).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&unfinished).unwrap(), b"not yours");
            assert!(!restored.exists());
        }

        #[test]
        fn breaking_a_file_that_is_not_there_leaves_nothing() {
            let directory = TestDirectory::new("zstd-no-file");
            let [absent, restored] = ["absent", "restored"].map(|name| directory.path().join(name));
            let error = restore(&absent, &restored).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::NotFound);
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
        }
    }
}

mod levels {
    use bitcoin2050_zstd::CompressionLevel;
    use bitcoin2050_zstd::frame_info::{FrameHead, frame_head};
    use bitcoin2050_zstd::stream::write::Encoder;
    use std::io::Write;

    /// The window of a stream longer than any of them, in KiB; `None` if this is no zstd frame.
    fn window_kib_at(level: i32) -> Option<u64> {
        let mut encoder = Encoder::new(Vec::new(), CompressionLevel::new(level).unwrap());
        encoder.set_pledged_source_size(Some(1 << 30)).unwrap();
        encoder.write_all(b"the beginning").unwrap();
        encoder.flush().unwrap();
        match frame_head(encoder.get_ref()).unwrap() {
            FrameHead::Zstandard(head) => Some(head.window_size_bytes / 1024),
            FrameHead::Skippable { .. } => None,
        }
    }

    #[test]
    fn derived_the_table_of_the_windows_is_right() {
        let page = include_str!("../../../guide/zstd/levels.md");
        let expected = [
            (-5..=-1, 512, "| below 0, 1 and 2 | 512 KiB |"),
            (1..=2, 512, "| below 0, 1 and 2 | 512 KiB |"),
            (0..=0, 2 << 10, "0 is another name for 3."),
            (3..=8, 2 << 10, "| 3 to 8 | 2 MiB |"),
            (9..=16, 4 << 10, "| 9 to 16 | 4 MiB |"),
            (17..=19, 8 << 10, "| 17 to 19 | 8 MiB |"),
            (20..=20, 32 << 10, "| 20 | 32 MiB |"),
            (21..=21, 64 << 10, "| 21 | 64 MiB |"),
            (22..=22, 128 << 10, "| 22 | 128 MiB |"),
        ];
        for (levels, window_kib, row) in expected {
            assert!(page.contains(row), "{row}");
            for level in levels {
                assert_eq!(window_kib_at(level), Some(window_kib), "level {level}");
            }
        }
    }
}

mod picture {
    include!(concat!(env!("OUT_DIR"), "/zstd_strangers_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        /// "The limit is for everything in `upload` together, even if it holds many frames."
        #[test]
        fn breaking_many_small_frames_do_not_pass_the_limit_together() {
            let options = EncoderOptions::new(CompressionLevel::DEFAULT);
            let half = compress(&vec![0; 5 << 20], &options);
            assert_eq!(open_picture(&half).unwrap().len(), 5 << 20);
            let twice = [half.as_slice(), half.as_slice()].concat();
            assert!(matches!(open_picture(&twice), Err(DecodeError::Limit(_))));
        }

        #[test]
        fn breaking_no_changed_or_cut_bytes_panic() {
            let options = EncoderOptions::new(CompressionLevel::DEFAULT);
            let picture = compress(&[1, 2, 3].repeat(1_000), &options);
            for changed in changes(&picture, 1) {
                if let Ok(opened) = open_picture(&changed) {
                    assert!(opened.len() as u64 <= LARGEST_PICTURE_BYTES);
                }
            }
            for cut in cuts(&picture, 1) {
                assert!(open_picture(cut).is_err());
            }
        }
    }
}

mod upload {
    include!(concat!(env!("OUT_DIR"), "/zstd_strangers_2.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_zstd::error::LimitExceeded;

        #[test]
        fn breaking_a_window_above_the_limit_is_refused_before_any_byte() {
            // Level 22, whose window is 128 MiB: only its beginning is needed.
            let mut encoder = bitcoin2050_zstd::stream::write::Encoder::new(
                Vec::new(),
                CompressionLevel::new(22).unwrap(),
            );
            encoder.set_pledged_source_size(Some(1 << 30)).unwrap();
            encoder.write_all(b"the beginning").unwrap();
            encoder.flush().unwrap();

            let mut received = Vec::new();
            let error = receive(
                encoder.get_ref().as_slice(),
                &mut received,
                &limits().unwrap(),
            )
            .unwrap_err();
            assert!(matches!(
                refusal_of(&error),
                Some(DecodeError::Limit(LimitExceeded::Window { .. }))
            ));
            assert_eq!(received, []);
        }

        #[test]
        fn neutral_level_nineteen_fits_the_limits_of_the_page() {
            let options = EncoderOptions::new(CompressionLevel::new(19).unwrap());
            let upload = compress(&vec![3; 9 << 20], &options);
            let received = receive(upload.as_slice(), &mut io::sink(), &limits().unwrap());
            assert_eq!(received.unwrap(), 9 << 20);
        }
    }
}

mod dictionaries {
    include!(concat!(env!("OUT_DIR"), "/zstd_dictionaries_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        const MESSAGE: &[u8] = br#"{"user":812,"action":"logout","status":"accepted"}"#;

        fn learned_from(action: &str) -> Vec<u8> {
            let messages: Vec<String> = (0..500)
                .map(|user| format!(r#"{{"user":{user},"action":"{action}","status":"accepted"}}"#))
                .collect();
            learn(&messages).unwrap()
        }

        fn packed_with(learned: &[u8]) -> Vec<u8> {
            let dictionary = EncoderDictionary::parse(learned).unwrap();
            compress_with_dictionary(MESSAGE, &EncoderOptions::default(), &dictionary)
        }

        #[test]
        fn breaking_a_damaged_dictionary_never_gives_another_message() {
            let learned = learned_from("login");
            let packed = packed_with(&learned);
            let bad = changes(&learned, 1).chain(cuts(&learned, 1).map(<[u8]>::to_vec));
            for bytes in bad {
                let Ok(dictionary) = Dictionary::parse(&bytes) else {
                    continue;
                };
                if let Ok(opened) = open(&packed, &dictionary) {
                    assert_eq!(opened, MESSAGE);
                }
            }
        }

        #[test]
        fn breaking_another_dictionary_or_none_is_refused() {
            let packed = packed_with(&learned_from("login"));
            let other = Dictionary::parse(&learned_from("payment")).unwrap();
            assert!(matches!(
                open(&packed, &other),
                Err(DecodeError::DictionaryMismatch { .. })
            ));
            let limits = DecoderLimits::for_output(LARGEST_MESSAGE_BYTES);
            assert!(matches!(
                decompress(&packed, &limits, None),
                Err(DecodeError::DictionaryRequired { .. })
            ));
        }

        #[test]
        fn breaking_too_little_to_learn_from_is_an_error() {
            assert!(learn(&[]).is_err());
            assert!(learn(&["abc".to_owned()]).is_err());
        }

        /// "It holds pieces of the messages you gave."
        #[test]
        fn derived_a_dictionary_holds_pieces_of_the_messages() {
            let learned = learned_from("a-word-of-ours");
            let word = b"a-word-of-ours";
            assert!(learned.windows(word.len()).any(|bytes| bytes == word));
        }

        /// "The dictionary takes 110 KiB at most, unless you say otherwise."
        #[test]
        fn derived_the_usual_size_is_the_one_of_the_page() {
            assert_eq!(TrainingOptions::new().dictionary_bytes, 110 * 1024);
        }
    }
}

mod connections {
    include!(concat!(env!("OUT_DIR"), "/zstd_connections_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_zstd::DecodeError;
        use bitcoin2050_zstd::stream::refusal_of;

        fn sent(messages: &[&str]) -> Encoder<'static, Vec<u8>> {
            let mut encoder = Encoder::new(Vec::new(), CompressionLevel::DEFAULT);
            for message in messages {
                send(&mut encoder, message).unwrap();
            }
            encoder
        }

        #[test]
        fn passing_a_message_can_be_read_before_the_end_of_the_stream() {
            let encoder = sent(&["hello", "again"]);
            let mut decoder = Decoder::new(encoder.get_ref().as_slice());
            assert_eq!(receive(&mut decoder).unwrap().as_deref(), Some("hello"));
            assert_eq!(receive(&mut decoder).unwrap().as_deref(), Some("again"));
        }

        #[test]
        fn breaking_a_connection_cut_without_goodbye_is_an_error() {
            let encoder = sent(&["hello"]);
            let mut decoder = Decoder::new(encoder.get_ref().as_slice());
            assert_eq!(receive(&mut decoder).unwrap().as_deref(), Some("hello"));
            let error = receive(&mut decoder).unwrap_err();
            assert!(matches!(
                refusal_of(&error),
                Some(DecodeError::Truncated { .. })
            ));
        }

        #[test]
        fn breaking_a_message_too_long_or_without_its_end_is_refused() {
            let too_long = "a".repeat(5_000);
            let encoder = sent(&[&too_long]);
            let mut decoder = Decoder::new(encoder.get_ref().as_slice());
            let error = receive(&mut decoder).unwrap_err();
            assert_eq!(error.to_string(), "message too long, or cut");

            let mut encoder = sent(&[]);
            encoder.write_all(b"no end of line").unwrap();
            let bytes = encoder.finish().unwrap();
            let error = receive(&mut Decoder::new(bytes.as_slice())).unwrap_err();
            assert_eq!(error.to_string(), "message too long, or cut");
        }
    }
}

mod raw_slices {
    include!(concat!(env!("OUT_DIR"), "/zstd_connections_2.rs"));

    mod tests {
        use super::*;
        use crate::damage::changes;

        /// Whatever arrives, the loop ends, and gives no more than the message could hold.
        #[test]
        fn breaking_changed_bytes_end_the_loop() {
            let packed = encode_all(
                b"a message. a message.".as_slice(),
                CompressionLevel::DEFAULT,
            );
            for changed in changes(&packed.unwrap(), 1) {
                let mut decoder = Decoder::new();
                let mut opened = Vec::new();
                for bytes in changed.chunks(3) {
                    if arrived(&mut decoder, bytes, &mut opened).is_err() {
                        break;
                    }
                }
                assert!(opened.len() < 1_000);
            }
        }

        #[test]
        fn neutral_no_byte_changes_nothing() {
            let mut opened = Vec::new();
            arrived(&mut Decoder::new(), &[], &mut opened).unwrap();
            assert_eq!(opened, []);
        }

        #[test]
        fn passing_an_output_of_exactly_the_room_ends() {
            for size in [4095, 4096, 4097, 8192] {
                let packed = encode_all(vec![5; size].as_slice(), CompressionLevel::DEFAULT);
                let mut decoder = Decoder::new();
                let mut opened = Vec::new();
                arrived(&mut decoder, &packed.unwrap(), &mut opened).unwrap();
                assert_eq!(opened.len(), size);
                decoder.finish(&mut []).unwrap();
            }
        }
    }
}

mod frames {
    include!(concat!(env!("OUT_DIR"), "/zstd_frames_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        #[test]
        fn breaking_a_cut_file_is_an_error_unless_it_ends_with_a_frame() {
            let options = EncoderOptions::default();
            let first = compress(&[1; 1_000], &options);
            let file = [first.as_slice(), compress(&[2; 5_000], &options).as_slice()].concat();
            for cut in cuts(&file, 1) {
                let is_whole = cut.is_empty() || cut.len() == first.len();
                assert_eq!(frames_of(cut).is_ok(), is_whole, "{} bytes", cut.len());
            }
        }

        #[test]
        fn breaking_changed_bytes_end_the_loop() {
            let file = compress(&[1; 1_000], &EncoderOptions::default());
            for changed in changes(&file, 1) {
                if let Ok(frames) = frames_of(&changed) {
                    assert_eq!(frames.len(), 1);
                }
            }
        }
    }
}
