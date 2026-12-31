// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Peers that send something else than messages.

mod your_own_sockets {
    include!(concat!(env!("OUT_DIR"), "/p2p_your_own_sockets_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        fn ping() -> Vec<u8> {
            let mut transport = Transport::new_v1(Network::Mainnet);
            let ping = NetworkMessage::Ping(PingNonce(7));
            transport.queue_message(&ping.to_frame()).unwrap();
            transport.take_bytes_to_send()
        }

        #[test]
        fn breaking_a_changed_message_is_never_the_message_that_was_sent() {
            for changed in changes(&ping(), 1) {
                let mut transport = Transport::new_v1(Network::Mainnet);
                let heard = receive(&mut transport, &changed).unwrap_or_default();
                assert_ne!(heard, [NetworkMessage::Ping(PingNonce(7))]);
            }
        }

        #[test]
        fn neutral_a_message_not_finished_yet_gives_nothing_and_no_error() {
            for cut in cuts(&ping(), 1) {
                let mut transport = Transport::new_v1(Network::Mainnet);
                assert!(receive(&mut transport, cut).unwrap().is_empty());
            }
        }

        #[test]
        fn breaking_noise_ends_an_encrypted_connection_or_waits() {
            let secrets = HandshakeSecrets::generate().unwrap();
            let mut answerer = Transport::new_responder(Network::Mainnet, secrets);
            assert!(receive(&mut answerer, &[0x42; 8_192]).is_err());
        }
    }
}

mod announcement {
    include!(concat!(
        env!("OUT_DIR"),
        "/partial_archives_tell_your_peers_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::cuts;

        #[test]
        fn breaking_an_announcement_cut_short_or_too_long_is_an_error() {
            let announcement = ArchiveAnnouncement {
                unit_blocks: STANDARD_UNIT_BLOCKS.get(),
                class_count: 20,
                served_classes: BTreeSet::from([3]),
            };
            let mut bytes = announcement.encode().unwrap();
            for cut in cuts(&bytes, 1) {
                assert!(ArchiveAnnouncement::decode(cut).is_err());
            }
            bytes.push(0);
            assert!(ArchiveAnnouncement::decode(&bytes).is_err());
        }
    }
}
