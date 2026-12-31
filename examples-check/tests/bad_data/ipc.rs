// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! The miner of the guide against a node of this test, which gives good answers, then bad ones.

mod fake_node;

mod mining {
    include!(concat!(env!("OUT_DIR"), "/ipc_mine_and_send_1.rs"));

    mod tests {
        use super::super::fake_node::{FakeNode, connect};
        use super::*;
        use bitcoin2050_ipc::node_client::CreateOptions;

        const OP_TRUE: u8 = 0x51;

        fn outcome_with(node: &std::sync::Arc<FakeNode>) -> Result<bool, Box<dyn Error>> {
            let mining = connect(node).make_mining()?;
            let template = mining
                .create_new_block(CreateOptions::default(), None)?
                .ok_or("no template")?;
            mine_and_send(&template, &NetworkParameters::REGTEST, &[OP_TRUE], 7)
        }

        #[test]
        fn passing_the_block_found_is_one_that_the_node_takes() {
            let node = FakeNode::good();
            assert!(outcome_with(&node).unwrap());
            let taken = node.taken.lock().unwrap();
            assert_eq!(taken.len(), 1);
            let coinbase = &taken[0].transactions[0];
            assert_eq!(coinbase.outputs[0].script_pubkey, [OP_TRUE]);
        }

        #[test]
        fn breaking_answers_that_do_not_read_are_errors_and_send_nothing() {
            let damages: [fn(&mut FakeNode); 7] = [
                |node| node.header.truncate(79),
                |node| node.header.clear(),
                |node| node.path[0].truncate(31),
                |node| node.path[0].push(0),
                |node| node.coinbase.required_outputs[0].truncate(8),
                |node| node.coinbase.required_outputs[0].push(0),
                |node| node.coinbase.required_outputs[0].clear(),
            ];
            for damage in damages {
                let node = FakeNode::changed(damage);
                assert!(outcome_with(&node).is_err());
                assert!(node.taken.lock().unwrap().is_empty());
            }
        }

        /// An answer without an error is not a block accepted.
        #[test]
        fn breaking_a_refused_block_is_an_error_with_the_reason() {
            // The commitment to the witnesses is gone.
            let node = FakeNode::changed(|node| node.coinbase.required_outputs.clear());
            let refusal = outcome_with(&node).unwrap_err().to_string();
            assert!(
                refusal.starts_with("the node refused the block: "),
                "{refusal}"
            );
        }

        #[test]
        fn derived_the_root_from_the_path_is_that_of_the_whole_block() {
            let node = FakeNode::good();
            assert!(outcome_with(&node).unwrap());
            let block = &node.taken.lock().unwrap()[0];
            let root = merkle_root(&block.transactions[0], &node.path).unwrap();
            assert_eq!(root, block.compute_merkle_root().root());
        }
    }
}

mod first_look {
    include!(concat!(env!("OUT_DIR"), "/ipc_get_a_block_1.rs"));

    mod tests {
        use super::super::fake_node::{FakeNode, connect};
        use super::*;

        #[test]
        fn passing_the_reward_and_the_fees_are_told() {
            let node = FakeNode::good();
            let mining = connect(&node).make_mining().unwrap();
            let expected = (node.coinbase.reward_sats, node.fees.iter().sum());
            assert_eq!(next_block_sats(&mining).unwrap(), expected);
        }

        #[test]
        fn breaking_a_node_that_gives_no_block_is_an_error() {
            let node = FakeNode::changed(|node| node.has_template = false);
            let mining = connect(&node).make_mining().unwrap();
            assert!(next_block_sats(&mining).is_err());
        }
    }
}

mod better_blocks {
    include!(concat!(env!("OUT_DIR"), "/ipc_follow_the_chain_1.rs"));

    mod tests {
        use super::super::fake_node::{FakeNode, connect};
        use super::*;
        use bitcoin2050_ipc::node_client::CreateOptions;

        fn first_template(node: &std::sync::Arc<FakeNode>) -> BlockTemplateClient {
            let mining = connect(node).make_mining().unwrap();
            let template = mining.create_new_block(CreateOptions::default(), None);
            template.unwrap().unwrap()
        }

        #[test]
        fn passing_nothing_better_keeps_the_same_work() {
            // A minute without news, then a better block, then a minute again.
            let node = FakeNode::changed(|node| node.waits = vec![false, true, false].into());
            let mut turns = 0;
            follow(first_template(&node), |template| {
                assert_eq!(template.get_block_header().unwrap(), node.header);
                turns += 1;
                turns < 4
            })
            .unwrap();
            assert_eq!(turns, 4);
        }

        #[test]
        fn breaking_a_node_that_leaves_ends_the_loop() {
            let node = FakeNode::good();
            let mut turns = 0;
            // No answer is left: the node refuses the call.
            let error = follow(first_template(&node), |_| {
                turns += 1;
                true
            });
            assert!(matches!(error, Err(ClientError::Remote(_))));
            assert_eq!(turns, 1);
        }
    }
}

mod new_blocks {
    include!(concat!(env!("OUT_DIR"), "/ipc_follow_the_chain_2.rs"));

    mod tests {
        use super::super::fake_node::{FakeNode, connect};
        use super::*;

        fn seen_with(tips: Vec<Option<(i32, Vec<u8>)>>) -> (Vec<i32>, Result<(), ClientError>) {
            let node = FakeNode::changed(|node| node.tips = tips.into());
            let mining = connect(&node).make_mining().unwrap();
            let mut heights = Vec::new();
            let outcome = watch(&mining, |height, _| {
                heights.push(height);
                true
            });
            (heights, outcome)
        }

        #[test]
        fn passing_each_new_block_is_seen_once_until_the_node_stops() {
            let tips = vec![
                Some((7, vec![1; 32])),
                Some((7, vec![1; 32])),
                Some((6, vec![2; 32])),
                None,
            ];
            let (heights, outcome) = seen_with(tips);
            outcome.unwrap();
            assert_eq!(heights, [7, 6]);
        }

        #[test]
        fn breaking_a_hash_of_another_size_is_an_error() {
            for size in [0, 31, 33] {
                let (heights, outcome) = seen_with(vec![Some((7, vec![1; size]))]);
                assert!(matches!(outcome, Err(ClientError::Protocol(_))));
                assert_eq!(heights, []);
            }
        }
    }
}
