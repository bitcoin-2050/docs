// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! A chain, its mempool and its miner, written with the examples of `block-template` put together, then
//! given bad transactions, conflicts, and a coinbase that claims too much.
//!
//! Each module is inside the one before, so that its tests see the private parts of all of them.

include!(concat!(env!("OUT_DIR"), "/block_template_next_block_1.rs"));

mod waiting {
    include!(concat!(
        env!("OUT_DIR"),
        "/block_template_waiting_transactions_1.rs"
    ));

    mod departures {
        include!(concat!(
            env!("OUT_DIR"),
            "/block_template_waiting_transactions_2.rs"
        ));

        mod mining {
            include!(concat!(env!("OUT_DIR"), "/block_template_mine_it_1.rs"));

            mod json {
                include!(concat!(
                    env!("OUT_DIR"),
                    "/block_template_getblocktemplate_1.rs"
                ));

                mod fallback {
                    include!(concat!(env!("OUT_DIR"), "/block_template_safety_1.rs"));

                    mod proposal {
                        include!(concat!(
                            env!("OUT_DIR"),
                            "/block_template_check_a_proposal_1.rs"
                        ));

                        mod tests;
                    }
                }
            }
        }
    }
}
