// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Snapshots that lie, records that are missing, and stores of coins that are given false ones.

mod read_the_coins {
    include!(concat!(env!("OUT_DIR"), "/snapshot_read_the_coins_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{cuts, file};

        #[test]
        fn breaking_a_snapshot_cut_short_or_with_more_bytes_is_an_error() {
            let mut bytes = file("utxo.dat");
            for cut in cuts(&bytes, 4_001) {
                assert!(count_and_total(cut).is_err(), "{} bytes", cut.len());
            }
            bytes.push(0);
            assert!(count_and_total(bytes.as_slice()).is_err());
        }
    }
}

mod coins_of_an_address {
    include!(concat!(env!("OUT_DIR"), "/snapshot_read_the_coins_2.rs"));

    mod tests {
        use super::*;
        use crate::damage::file;

        #[test]
        fn breaking_a_wrong_address_is_an_error_and_not_an_empty_list() {
            let snapshot = file("utxo.dat");
            assert!(coins_of(snapshot.as_slice(), &["bc1qwrong"]).is_err());
            assert!(coins_of(&snapshot[..100], &[]).is_err());
            assert_eq!(coins_of(snapshot.as_slice(), &[]).unwrap(), []);
        }
    }
}

mod check_a_snapshot {
    include!(concat!(env!("OUT_DIR"), "/snapshot_check_a_snapshot_2.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts, file};

        #[test]
        fn breaking_a_snapshot_changed_or_cut_anywhere_is_refused() {
            let bytes = file("utxo.dat");
            let anchor = anchor().unwrap();
            for changed in changes(&bytes, 3_001) {
                assert!(verify_snapshot(changed.as_slice(), &anchor).is_err());
            }
            for cut in cuts(&bytes, 9_001) {
                assert!(verify_snapshot(cut, &anchor).is_err());
            }
        }
    }
}

mod load_into_a_store {
    include!(concat!(env!("OUT_DIR"), "/snapshot_load_into_a_store_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{TestDirectory, file, last_changed};

        fn anchor() -> SnapshotAnchor {
            let hash = "8745328347f9286e0ae0267cd38503a34115d2c325d5754bd111a6d3453a84ed";
            SnapshotAnchor::from_trusted_values(
                Network::Regtest,
                114,
                "552b2a9fbb00b5ddd353bda64b905adaff60ae37ccbf5587cf9a6e19a0607e82"
                    .parse()
                    .unwrap(),
                UtxoSetHash::from_display_hex(hash).unwrap(),
            )
        }

        /// "No store is made before the hash is right."
        #[test]
        fn breaking_a_false_snapshot_leaves_no_store() {
            let directory = TestDirectory::new("false-snapshot");
            let snapshot = directory.path().join("utxo.dat");
            let store = directory.path().join("coins");
            let true_bytes = file("utxo.dat");
            for bytes in [
                Vec::new(),
                true_bytes[..true_bytes.len() / 2].to_vec(),
                last_changed(&true_bytes),
            ] {
                std::fs::write(&snapshot, bytes).unwrap();
                assert!(load(&snapshot, &anchor(), &store).is_err());
                assert!(!store.exists());
            }
        }
    }
}

mod check_a_chain {
    include!(concat!(env!("OUT_DIR"), "/swiftsync_check_a_chain_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{cuts, file, last_changed};

        fn chain() -> (Vec<Vec<u8>>, Vec<Vec<u8>>, Vec<u8>) {
            let blocks = list_in("chain-blocks.dat").unwrap();
            (
                blocks,
                list_in("chain-undo.dat").unwrap(),
                file("chain-hints.dat"),
            )
        }

        #[test]
        fn breaking_a_missing_block_or_record_is_an_error() {
            let (blocks, records, hints) = chain();
            assert!(check(&blocks[1..], &records, &hints).is_err());
            assert!(check(&blocks, &records[1..], &hints).is_err());
            assert!(check(&blocks[1..], &records[1..], &hints).is_err());
            assert!(check(&[], &[], &hints).is_err());
        }

        #[test]
        fn breaking_a_lie_in_the_coins_or_the_hints_is_an_error() {
            let (blocks, records, hints) = chain();
            // The records of two blocks that spend, exchanged.
            let mut exchanged = records.clone();
            exchanged.swap(150, 200);
            assert_ne!(exchanged[150], records[150]);
            assert!(check(&blocks, &exchanged, &hints).is_err());
            assert!(check(&blocks, &records, &last_changed(&hints)).is_err());
            for cut in cuts(&hints, 101) {
                assert!(check(&blocks, &records, cut).is_err());
            }
        }

        /// The work of a header of regtest is done again in a few tries.
        fn mined_again(block: &[u8]) -> Vec<u8> {
            use bitcoin2050_consensus::{NetworkParameters, check_proof_of_work};
            let mut block = block.to_vec();
            for nonce in 0_u32.. {
                block[76..80].copy_from_slice(&nonce.to_le_bytes());
                let header = BlockHeader::decode(&mut ByteReader::new(&block)).unwrap();
                if check_proof_of_work(&header, &NetworkParameters::REGTEST).is_ok() {
                    break;
                }
            }
            block
        }

        /// Each block has its work and its coins, and the chain is none.
        #[test]
        fn breaking_blocks_that_do_not_follow_each_other_are_an_error() {
            let (mut blocks, records, hints) = chain();
            assert!(check(&blocks, &records, &hints).is_ok());
            blocks[100][4..36].fill(0x42);
            blocks[100] = mined_again(&blocks[100]);
            let error = check(&blocks, &records, &hints).unwrap_err();
            assert_eq!(error.to_string(), "these blocks are not a chain");
        }

        #[test]
        fn breaking_a_changed_block_is_an_error() {
            let (mut blocks, records, hints) = chain();
            blocks[200] = last_changed(&blocks[200]);
            assert!(check(&blocks, &records, &hints).is_err());
        }
    }
}

mod undo_records {
    include!(concat!(env!("OUT_DIR"), "/swiftsync_undo_records_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::file;

        /// The only cuts that read are those between two records.
        #[test]
        fn breaking_a_list_cut_inside_a_record_is_an_error() {
            let bytes = file("chain-undo.dat");
            let (whole_count, _) = spent_in(&bytes).unwrap();
            assert_eq!(whole_count, 1_762);
            assert!(spent_in(&bytes[..bytes.len() - 1]).is_err());
            assert!(spent_in(&bytes[..3]).is_err());
            assert_eq!(spent_in(&[]).unwrap(), (0, 0));
        }
    }
}

mod ask_and_answer {
    include!(concat!(env!("OUT_DIR"), "/swiftsync_ask_and_answer_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::cuts;

        #[test]
        fn breaking_a_bad_request_or_a_bad_record_gets_no_answer() {
            let block_hash = BlockHash::default();
            let request = GetSpentCoins {
                block_hash,
                cutoff: Cutoff::AllCoins,
            }
            .encode();
            assert!(answer(&request, |_| None).is_err());
            assert!(answer(&request, |_| Some(vec![0xff; 9])).is_err());
            for cut in cuts(&request, 1) {
                assert!(answer(cut, |_| Some(vec![0])).is_err());
            }
        }
    }
}

mod load_a_whole_set {
    include!(concat!(
        env!("OUT_DIR"),
        "/utxo_store_load_a_whole_set_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::TestDirectory;

        #[test]
        fn breaking_a_coin_given_twice_is_an_error() {
            let directory = TestDirectory::new("twice");
            let outpoint = OutPoint {
                txid: [1; 32],
                output_index: 0,
            };
            let coin = Coin {
                height: 1,
                is_coinbase: false,
                amount_sats: 1,
                script_pubkey: vec![0x51].into(),
            };
            let base = BlockTag {
                height: 1,
                block_hash: [1; 32],
            };
            let twice = vec![(outpoint, coin.clone()), (outpoint, coin)];
            assert!(load(&directory.path().join("coins"), twice, base).is_err());
        }

        #[test]
        fn neutral_no_coin_at_all_makes_an_empty_store() {
            let directory = TestDirectory::new("no-coin");
            let base = BlockTag {
                height: 1,
                block_hash: [1; 32],
            };
            let store = load(&directory.path().join("coins"), vec![], base).unwrap();
            assert_eq!(store.coin_count(), 0);
        }
    }
}

mod open_again {
    include!(concat!(env!("OUT_DIR"), "/utxo_store_open_again_1.rs"));

    mod tests {
        use std::fs;

        use bitcoin2050_utxo_store::{BulkLoad, ScriptTable};

        use super::*;
        use crate::damage::TestDirectory;

        /// A store that is damaged must never be replaced by a new empty one.
        #[test]
        fn breaking_a_damaged_store_is_an_error_and_is_kept() {
            let directory = TestDirectory::new("damaged-store");
            let path = directory.path().join("coins");
            drop(open(&path).unwrap());
            let files = || {
                let mut names: Vec<_> = fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .collect();
                names.sort();
                names
            };
            let before = files();
            for file in &before {
                let whole = fs::read(file).unwrap();
                fs::write(file, &whole[..whole.len() / 2]).unwrap();
            }
            assert!(open(&path).is_err());
            assert_eq!(files(), before);
        }

        /// The very first creation, stopped before its end.
        #[test]
        fn breaking_an_interrupted_creation_does_not_block_the_next_one() {
            let directory = TestDirectory::new("interrupted");
            let path = directory.path().join("coins");
            let start = BlockTag {
                height: 0,
                block_hash: [0; 32],
            };
            let options = PageStoreOptions::default();
            drop(BulkLoad::create(&path, ScriptTable::new(), start, options).unwrap());
            assert!(path.exists());
            assert_eq!(open(&path).unwrap().last_commit().tag.height, 0);
        }

        /// A name without a directory before it: the parent is where the program runs.
        #[test]
        fn neutral_a_store_named_without_its_parent_opens() {
            let name = format!("open-again-relative-{}", std::process::id());
            let height = open(Path::new(&name)).unwrap().last_commit().tag.height;
            fs::remove_dir_all(&name).unwrap();
            assert_eq!(height, 0);
        }

        #[test]
        fn breaking_a_directory_that_holds_something_else_is_an_error_and_is_kept() {
            let directory = TestDirectory::new("something-else");
            let precious = directory.path().join("precious.txt");
            fs::write(&precious, "years of work").unwrap();
            assert!(open(directory.path()).is_err());
            assert_eq!(fs::read_to_string(&precious).unwrap(), "years of work");
        }
    }
}

mod apply_and_undo {
    include!(concat!(env!("OUT_DIR"), "/utxo_store_apply_and_undo_1.rs"));

    mod tests {
        use bitcoin2050_utxo_store::{ApplyError, ReferenceStore};

        use super::*;

        fn block(spent: Vec<OutPoint>, created: Vec<(OutPoint, bool)>) -> BlockChanges {
            let created = created
                .into_iter()
                .map(|(outpoint, is_coinbase)| {
                    let coin = Coin {
                        height: 1,
                        is_coinbase,
                        amount_sats: 1,
                        script_pubkey: vec![0x51].into(),
                    };
                    CoinCreation {
                        outpoint,
                        coin,
                        rule: CreationRule::MustBeNew,
                    }
                })
                .collect();
            BlockChanges {
                transactions: vec![TransactionChanges { spent, created }],
            }
        }

        /// What the pages say of the rules the store applies, and of those it does not.
        #[test]
        fn derived_the_store_applies_the_rules_the_page_names_and_no_other() {
            let outpoint = OutPoint {
                txid: [7; 32],
                output_index: 0,
            };
            let mut store = ReferenceStore::new();
            let missing = store.apply_block(&block(vec![outpoint], vec![]));
            assert!(matches!(missing, Err(ApplyError::MissingCoin { .. })));
            store
                .apply_block(&block(vec![], vec![(outpoint, true)]))
                .unwrap();
            let twice = store.apply_block(&block(vec![], vec![(outpoint, true)]));
            assert!(matches!(twice, Err(ApplyError::DuplicateCoin { .. })));
            // A coinbase spent at once: invalid, and not for the store to say.
            store.apply_block(&block(vec![outpoint], vec![])).unwrap();
        }
    }
}
