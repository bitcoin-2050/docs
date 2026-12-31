// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Bytes that were packed, then damaged.

mod many_values {
    include!(concat!(
        env!("OUT_DIR"),
        "/compact_encoding_many_values_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        #[test]
        fn breaking_a_container_cut_short_is_an_error_and_a_changed_one_never_panics() {
            let payments = [1, 2].map(|height| Payment {
                height,
                key: [7; 32],
            });
            let bytes = encode(&payments);
            for cut in cuts(&bytes, 1) {
                assert!(decode(cut).is_err());
            }
            for changed in changes(&bytes, 1) {
                // There is no checksum, as the page says: a changed height or key still reads.
                if let Ok(read) = decode(&changed) {
                    assert_eq!(read.len(), 2);
                }
            }
        }
    }
}

mod whole_chain {
    include!(concat!(env!("OUT_DIR"), "/block_codec_whole_chain_1.rs"));

    mod tests {
        use bitcoin2050_block_codec::positions::PositionError;

        use super::*;
        use crate::damage::file;

        /// "Lose the table, and the txids are lost with it."
        #[test]
        fn breaking_a_table_with_a_hole_is_an_error() {
            let packed = encode_block(&file("block.raw")).unwrap();
            let txid = external_txids_of(&packed).unwrap()[0];
            let table = Txids(vec![vec![txid]]);
            let position = ExternalReference::Position(ExternalPosition {
                height_gap: 1,
                rank: 0,
            });
            let positioned = position_external_txids(&packed, 2, &[position], &table).unwrap();
            assert_eq!(
                restore_external_txids(&positioned, 2, &table).unwrap(),
                packed
            );

            // The table of another branch: the checksum of the txids tells.
            let block = file("block.raw");
            assert_eq!(read_back(&positioned, 2, &table).unwrap(), block);
            let other_branch = Txids(vec![vec![[0x42; 32]]]);
            assert!(matches!(
                restore_external_txids(&positioned, 2, &other_branch),
                Err(PositionError::TxidsChecksumMismatch { .. })
            ));
            assert!(read_back(&positioned, 2, &other_branch).is_err());

            // Somebody made a block with other txids, and a checksum that agrees: the header tells.
            let mut forged_block = packed.clone();
            let place = forged_block
                .windows(txid.len())
                .position(|bytes| bytes == txid)
                .unwrap();
            forged_block[place] ^= 1;
            let forged_txid = external_txids_of(&forged_block).unwrap()[0];
            let forged_table = Txids(vec![vec![forged_txid]]);
            let forged =
                position_external_txids(&forged_block, 2, &[position], &forged_table).unwrap();
            assert!(restore_external_txids(&forged, 2, &forged_table).is_ok());
            assert!(read_back(&forged, 2, &forged_table).is_err());

            assert!(restore_external_txids(&positioned, 2, &Txids::default()).is_err());
            assert!(position_external_txids(&packed, 2, &[], &table).is_err());
            let other = Txids(vec![vec![[0; 32]]]);
            assert!(position_external_txids(&packed, 2, &[position], &other).is_err());
        }
    }
}

mod masked_file {
    include!(concat!(
        env!("OUT_DIR"),
        "/obfuscation_read_a_masked_file_1.rs"
    ));

    mod tests {
        use std::fs;

        use super::*;
        use crate::damage::TestDirectory;

        #[test]
        fn breaking_a_short_file_or_a_damaged_key_is_an_error() {
            let directory = TestDirectory::with_blocks("masked-file");
            fs::write(directory.path().join("blk00000.dat"), [1, 2, 3]).unwrap();
            assert!(first_bytes(directory.path()).is_err());
            fs::write(directory.path().join("xor.dat"), [1, 2, 3]).unwrap();
            assert!(first_bytes(directory.path()).is_err());
            assert!(first_bytes(Path::new("no-such-directory")).is_err());
        }
    }
}

mod mask_your_files {
    include!(concat!(
        env!("OUT_DIR"),
        "/obfuscation_mask_your_files_1.rs"
    ));

    mod tests {
        use std::fs;

        use super::*;
        use crate::damage::TestDirectory;

        /// A copy of the files that forgot the key: a new one would turn them into noise.
        #[test]
        fn breaking_files_without_their_key_are_refused_and_get_no_new_one() {
            let directory = TestDirectory::new("forgotten-key");
            fs::write(directory.path().join("index.dat"), [1, 2, 3]).unwrap();
            assert!(key_of(directory.path()).is_err());
            assert!(!directory.path().join("xor.dat").exists());
        }

        /// A new key would make every file unreadable.
        #[test]
        fn breaking_a_damaged_key_is_never_replaced() {
            let directory = TestDirectory::new("damaged-key-file");
            let key_file = directory.path().join("xor.dat");
            for contents in [&[][..], &[1, 2, 3]] {
                fs::write(&key_file, contents).unwrap();
                assert!(key_of(directory.path()).is_err());
                assert_eq!(fs::read(&key_file).unwrap(), contents);
            }
        }
    }
}
