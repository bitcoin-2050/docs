// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Blocks that are not what they seem.

mod a_received_block {
    include!(concat!(
        env!("OUT_DIR"),
        "/validation_a_received_block_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts, file};

        #[test]
        fn passing_the_block_as_it_was_mined_is_sound_alone() {
            assert!(matches!(
                judge(&file("block.raw"), 170),
                Received::SoundAlone(_)
            ));
        }

        /// Whatever the byte changed, the copy is never taken for the block, and the block itself
        /// is only blamed when its header changed: it then lacks its work.
        #[test]
        fn breaking_a_changed_copy_is_never_sound() {
            for (position, changed) in changes(&file("block.raw"), 1).enumerate() {
                match judge(&changed, 170) {
                    Received::BadCopy => {}
                    Received::BadBlock(reason) => {
                        assert!(position < 80, "byte {position}: {reason}");
                        assert_eq!(reason, "high-hash");
                    }
                    Received::SoundAlone(_) => panic!("byte {position} changed, and sound"),
                }
            }
        }

        #[test]
        fn breaking_a_copy_cut_short_is_a_bad_copy() {
            for cut in cuts(&file("block.raw"), 1) {
                assert!(
                    matches!(judge(cut, 170), Received::BadCopy),
                    "{} bytes",
                    cut.len()
                );
            }
        }

        /// What the page says is not checked is not: this is why the block must not be relayed yet.
        #[test]
        fn neutral_the_place_in_the_chain_is_not_judged_here() {
            assert!(matches!(
                judge(&file("block.raw"), 900_000),
                Received::SoundAlone(_)
            ));
        }
    }
}

mod what_is_left {
    include!(concat!(env!("OUT_DIR"), "/validation_what_is_left_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts, file};

        const NOW: i64 = 1_800_000_000;

        /// The headers do not move, and the real block still has its place.
        fn assert_refused_and_the_real_one_accepted(bad: &[u8]) {
            let mut headers = Headers::starting_at(&file("block-0.raw")).unwrap();
            let tip_hash = headers.tip_hash;
            assert!(headers.accept(bad, NOW).is_err());
            assert_eq!((headers.ancestors.len(), headers.tip_hash), (1, tip_hash));
            headers.accept(&file("block-1.raw"), NOW).unwrap();
        }

        #[test]
        fn breaking_a_changed_copy_does_not_shut_the_real_block_out() {
            for changed in changes(&file("block-1.raw"), 1) {
                assert_refused_and_the_real_one_accepted(&changed);
            }
        }

        #[test]
        fn breaking_a_copy_cut_short_does_not_either() {
            for cut in cuts(&file("block-1.raw"), 1) {
                assert_refused_and_the_real_one_accepted(cut);
            }
        }

        #[test]
        fn breaking_a_block_out_of_order_is_refused() {
            assert_refused_and_the_real_one_accepted(&file("block-2.raw"));
        }

        /// A block whose scripts are found wrong later leaves, and another one takes its place.
        #[test]
        fn inverse_a_block_taken_back_leaves_its_place() {
            let mut headers = Headers::starting_at(&file("block-0.raw")).unwrap();
            headers.accept(&file("block-1.raw"), NOW).unwrap();
            let first = file("block-1.raw");
            let first_header = BlockView::decode_exact(&first).unwrap().header;
            let genesis = file("block-0.raw");
            let genesis_header = BlockView::decode_exact(&genesis).unwrap().header;

            // Not the last one, or the only one: nothing moves.
            headers.take_back(&genesis_header);
            assert_eq!(headers.ancestors.len(), 2);
            headers.take_back(&first_header);
            headers.take_back(&first_header);
            assert_eq!(headers.ancestors.len(), 1);
            headers.accept(&first, NOW).unwrap();
        }

        #[test]
        fn breaking_a_genesis_block_that_does_not_read_is_an_error() {
            for cut in cuts(&file("block-0.raw"), 7) {
                assert!(Headers::starting_at(cut).is_err());
            }
        }
    }
}

mod follow_a_chain {
    include!(concat!(env!("OUT_DIR"), "/validation_follow_a_chain_1.rs"));

    mod tests {
        use bitcoin2050_validation::chain::{ChainError, FeedError, PlacedError};

        use super::*;
        use crate::damage::{file, last_changed};

        /// What the validator says of `blocks`, the first one at height 1.
        fn refusal_of(blocks: Vec<Vec<u8>>) -> Option<FeedError<DecodeError>> {
            let verifier = ScriptVerifier::new();
            let mut validator = ChainValidator::starting_at_genesis(
                PreparedSet::new(),
                &file("block-0.raw"),
                &ChainParameters::MAINNET,
                &verifier,
                PipelineOptions::with_threads(NonZeroUsize::MIN),
            )
            .unwrap();
            validator
                .validate_every_batch_of(Waiting {
                    blocks,
                    next_height: 1,
                })
                .err()
        }

        #[test]
        fn passing_the_first_blocks_are_followed() {
            assert!(refusal_of(vec![file("block-1.raw"), file("block-2.raw")]).is_none());
            assert!(refusal_of(vec![]).is_none());
        }

        /// The blocks of the page go through the check of their place too.
        #[test]
        fn breaking_a_block_that_skips_one_is_refused_for_its_place() {
            let genesis = BlockView::decode_exact(&file("block-0.raw"))
                .unwrap()
                .header;
            let waiting = Waiting {
                blocks: vec![file("block-2.raw")],
                next_height: 1,
            };
            let mut placed =
                PlacedBatches::after(&genesis, &[], waiting, &ChainParameters::MAINNET);
            let refusal = placed.next_batch().unwrap().unwrap_err();
            assert!(matches!(refusal, PlacedError::OutOfPlace(_)), "{refusal}");
        }

        /// The fault is that of the source: the good block after it is not named.
        #[test]
        fn breaking_bytes_that_are_no_block_blame_no_other_block() {
            for bad in [vec![], vec![0; 12], vec![0; 79]] {
                let refusal = refusal_of(vec![bad, file("block-1.raw")]);
                assert!(matches!(refusal, Some(FeedError::Source(_))), "{refusal:?}");
            }
        }

        #[test]
        fn breaking_a_changed_block_is_named_by_its_height_and_its_hash() {
            let blocks = vec![file("block-1.raw"), last_changed(&file("block-2.raw"))];
            let Some(FeedError::Validation(ChainError::InvalidBlock(invalid))) = refusal_of(blocks)
            else {
                panic!("the changed block should be refused");
            };
            assert_eq!(invalid.height, 2);
            assert_eq!(
                invalid.block_hash.to_string(),
                "000000006a625f06636b8bb6ac7b960a8d03705d1ace08b1a19da3fdcc99ddbd"
            );
            assert_eq!(invalid.error.reject_reason(), Some("bad-txnmrklroot"));
        }
    }
}

mod a_few_blocks {
    include!(concat!(env!("OUT_DIR"), "/validation_a_few_blocks_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts, file};

        #[test]
        fn breaking_a_changed_or_cut_block_is_refused_and_leaves_no_coin() {
            let block = file("block-1.raw");
            let bad = changes(&block, 1).chain(cuts(&block, 1).map(<[u8]>::to_vec));
            for bytes in bad {
                let mut coins = PreparedSet::new();
                let refusal = connect(&mut coins, &[bytes], 1).unwrap();
                assert!(refusal.is_some_and(|reason| reason.starts_with("block 1: ")));
                assert_eq!(coins.coin_count(), 0);
            }
        }

        #[test]
        fn neutral_no_block_at_all_changes_nothing() {
            let mut coins = PreparedSet::new();
            assert_eq!(connect(&mut coins, &[], 1).unwrap(), None);
            assert_eq!(coins.coin_count(), 0);
        }
    }
}

mod reorganisations {
    include!(concat!(env!("OUT_DIR"), "/validation_reorganisations_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{cuts, file, last_changed};

        /// The valid blocks of a bad branch are taken back too.
        #[test]
        fn breaking_a_branch_with_one_bad_block_leaves_nothing_behind() {
            let bad_branches = [
                vec![last_changed(&file("block-1.raw"))],
                vec![file("block-1.raw"), last_changed(&file("block-2.raw"))],
                vec![file("block-1.raw"), Vec::new()],
            ];
            for branch in bad_branches {
                let mut coins = PreparedSet::new();
                assert!(connect(&mut coins, &branch, 1).unwrap().is_none());
                assert_eq!(coins.coin_count(), 0);
            }
            for cut in cuts(&file("block-1.raw"), 5) {
                assert!(
                    connect(&mut PreparedSet::new(), &[cut.to_vec()], 1)
                        .unwrap()
                        .is_none()
                );
            }
        }

        #[test]
        fn inverse_a_branch_connected_then_undone_leaves_no_coin() {
            let mut coins = PreparedSet::new();
            let branch = [file("block-1.raw"), file("block-2.raw")];
            let records = connect(&mut coins, &branch, 1).unwrap().unwrap();
            assert_eq!(coins.coin_count(), 2);
            disconnect_blocks(&mut coins, &records).unwrap();
            assert_eq!(coins.coin_count(), 0);
        }
    }
}

mod coins_on_disk {
    include!(concat!(env!("OUT_DIR"), "/validation_coins_on_disk_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{TestDirectory, file, last_changed};

        #[test]
        fn breaking_a_bad_block_leaves_the_store_at_the_block_before() {
            let directory = TestDirectory::new("coins-on-disk");
            let start = BlockTag {
                height: 0,
                block_hash: [0; 32],
            };
            let options = PageStoreOptions::default();
            let load =
                BulkLoad::create(directory.path(), ScriptTable::new(), start, options).unwrap();
            let mut store = OrderedStore(load.finish().unwrap().0);
            let blocks = [file("block-1.raw"), last_changed(&file("block-2.raw"))];

            let segment = ChainSegment::new(Network::Mainnet, 1, &blocks);
            let outcome = connect(&mut store, &segment).unwrap().outcome;

            assert_eq!(outcome.confirmed_block_count, 1);
            assert_eq!(outcome.first_failure.unwrap().height, 2);
            assert_eq!(store.0.coin_count(), 1);
        }
    }
}

mod from_files {
    include!(concat!(env!("OUT_DIR"), "/validation_from_files_1.rs"));

    mod tests {
        use std::fs;

        use bitcoin2050_validation::chain::ChainTip;

        use super::*;
        use crate::damage::{TestDirectory, write_as_a_stopped_node};

        fn tip() -> ChainTip {
            let hash = "000000006a625f06636b8bb6ac7b960a8d03705d1ace08b1a19da3fdcc99ddbd";
            ChainTip {
                height: 2,
                block_hash: hash.parse().unwrap(),
            }
        }

        #[test]
        fn breaking_files_that_are_cut_empty_or_missing_give_an_error() {
            let directory = TestDirectory::with_blocks("from-files");
            let file = directory.path().join("blk00001.dat");
            let whole = fs::read(&file).unwrap();
            for size in [0, 1, 7, 100, 300, 500] {
                write_as_a_stopped_node(&file, &whole[..size]);
                let validated = validate(directory.path(), ChainEnd::Named(tip()));
                assert!(validated.is_err(), "{size} bytes");
            }
            fs::remove_file(&file).unwrap();
            assert!(validate(directory.path(), ChainEnd::Named(tip())).is_err());
            assert!(validate(Path::new("no-such-directory"), ChainEnd::MostWork).is_err());
        }

        /// What the page says of files that are not all there: nothing tells but the tip.
        #[test]
        fn neutral_files_that_are_not_all_there_give_a_shorter_chain() {
            let directory = TestDirectory::with_blocks("from-files-shorter");
            let whole = validate(directory.path(), ChainEnd::MostWork).unwrap();
            assert_eq!(whole.tip, tip());
            // Block 1 is in this file, and blocks 0 and 2 in the other.
            fs::remove_file(directory.path().join("blk00000.dat")).unwrap();

            let shorter = validate(directory.path(), ChainEnd::MostWork).unwrap();

            assert_eq!(shorter.tip.height, 0);
        }

        #[test]
        fn breaking_a_tip_that_is_not_there_gives_an_error() {
            let other_height = ChainTip { height: 1, ..tip() };
            assert!(validate(Path::new("blocks"), ChainEnd::Named(other_height)).is_err());
            let other_hash = ChainTip {
                height: 2,
                block_hash: Default::default(),
            };
            assert!(validate(Path::new("blocks"), ChainEnd::Named(other_hash)).is_err());
        }
    }
}
