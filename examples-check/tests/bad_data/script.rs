// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Transactions that were changed, coins that are missing, and amounts that are false.

/// Text that is not hexadecimal, or cut in the middle of a byte.
const NOT_HEXADECIMAL: [&str; 4] = ["0", "zz", "+1", "00é"];

mod verify_a_transaction {
    include!(concat!(
        env!("OUT_DIR"),
        "/script_verify_a_transaction_1.rs"
    ));

    mod tests {
        use bitcoin2050_primitives::{Block, TransactionEncoding};

        use super::*;
        use crate::damage::{changes, file};

        /// The payment of block 170, and the coin it spends.
        fn first_payment() -> (Transaction, Vec<SpentOutput>) {
            let block = Block::decode_exact(&file("block.raw")).unwrap();
            let transaction = block.transactions[1].clone();
            // It sends its change back to the key it spends from.
            let script_pubkey = transaction.outputs[1].script_pubkey.to_vec();
            (
                transaction,
                vec![SpentOutput {
                    amount_sats: 5_000_000_000,
                    script_pubkey,
                }],
            )
        }

        #[test]
        fn breaking_a_changed_transaction_does_not_pass() {
            let (transaction, spent_outputs) = first_payment();
            let verifier = SignatureVerifier::new();
            verify(&verifier, &transaction, &spent_outputs).unwrap();
            for changed in changes(&transaction.encode(TransactionEncoding::WithWitness), 1) {
                if let Ok(decoded) = Transaction::decode_exact(&changed) {
                    assert!(verify(&verifier, &decoded, &spent_outputs).is_err());
                }
            }
        }

        #[test]
        fn breaking_a_list_of_coins_too_short_or_too_long_is_an_error() {
            let (transaction, spent_outputs) = first_payment();
            let verifier = SignatureVerifier::new();
            let twice = [spent_outputs.clone(), spent_outputs].concat();
            assert!(verify(&verifier, &transaction, &twice).is_err());
            assert!(verify(&verifier, &transaction, &[]).is_err());
        }

        /// "The amounts you give must be the real ones": an old input does not sign its own.
        #[test]
        fn neutral_a_false_amount_of_an_old_coin_goes_unseen() {
            let (transaction, mut spent_outputs) = first_payment();
            spent_outputs[0].amount_sats = 1;
            verify(&SignatureVerifier::new(), &transaction, &spent_outputs).unwrap();
        }

        #[test]
        fn breaking_text_that_is_not_hexadecimal_gives_nothing() {
            for text in super::super::NOT_HEXADECIMAL {
                assert_eq!(from_hex(text), None, "{text}");
            }
            assert_eq!(from_hex(""), Some(Vec::new()));
            assert_eq!(from_hex("00ffA0"), Some(vec![0x00, 0xff, 0xa0]));
        }
    }
}

mod why_refused {
    include!(concat!(env!("OUT_DIR"), "/script_why_refused_1.rs"));

    mod tests {
        use super::*;

        /// No input to judge: an error of the caller, and not the name of a rule.
        #[test]
        fn breaking_a_transaction_without_input_gets_no_verdict() {
            let empty = Transaction {
                version: 1,
                inputs: vec![],
                outputs: vec![],
                lock_time: 0,
            };
            assert!(verdict(&empty, &[]).is_err());
        }
    }
}

mod many_inputs {
    include!(concat!(env!("OUT_DIR"), "/script_many_inputs_1.rs"));

    mod tests {
        use bitcoin2050_primitives::Block;
        use bitcoin2050_script::SpentOutput;

        use super::*;
        use crate::damage::file;

        #[test]
        fn breaking_one_bad_input_is_found_on_any_number_of_threads() {
            let block = Block::decode_exact(&file("block.raw")).unwrap();
            let good = &block.transactions[1];
            let mut bad = good.clone();
            bad.outputs[0].value.0 -= 1;
            let script_pubkey = good.outputs[1].script_pubkey.to_vec();
            let coins = [SpentOutput {
                amount_sats: 5_000_000_000,
                script_pubkey,
            }];
            let verifier = SignatureVerifier::new();
            for thread_count in [1, 2, 7] {
                let threads = NonZeroUsize::new(thread_count).unwrap();
                let verdict_on = |transaction| {
                    let digests = TransactionDigests::new(transaction, &coins).unwrap();
                    verify_transaction(&verifier, &digests, ScriptFlags::POST_TAPROOT, threads)
                };
                assert_eq!(verdict_on(good), Ok(()));
                assert!(verdict_on(&bad).is_err());
            }
        }
    }
}

mod lent_coins {
    include!(concat!(env!("OUT_DIR"), "/script_many_inputs_2.rs"));

    mod tests {
        use bitcoin2050_primitives::Block;

        use super::*;
        use crate::damage::file;

        #[test]
        fn breaking_a_missing_coin_or_amount_is_an_error_and_no_panic() {
            let block = Block::decode_exact(&file("block.raw")).unwrap();
            let none = FoundCoins {
                amounts_sats: vec![],
                scripts: vec![],
            };
            assert!(digests_of(&block.transactions[1], &none).is_err());
            let no_amount = FoundCoins {
                amounts_sats: vec![],
                scripts: vec![Box::new([])],
            };
            assert!(no_amount.output_at(0).is_none());
            assert!(no_amount.output_at(usize::MAX).is_none());
        }
    }
}

mod count_signatures {
    include!(concat!(env!("OUT_DIR"), "/script_count_signatures_1.rs"));

    mod tests {
        use bitcoin2050_primitives::Block;

        use super::*;
        use crate::damage::file;

        /// A script left out would make the count too low, and a bad block look good.
        #[test]
        fn breaking_a_list_with_a_hole_is_an_error_and_not_a_low_count() {
            let block = Block::decode_exact(&file("block.raw")).unwrap();
            let rules = ScriptFlags::POST_TAPROOT;
            let script = block.transactions[1].outputs[1].script_pubkey.to_vec();
            let whole = [vec![], vec![script]];
            assert_eq!(
                costs_too_much(&block.transactions, &whole, rules),
                Ok(false)
            );
            for holed in [vec![], vec![vec![]], vec![vec![], vec![]]] {
                assert!(costs_too_much(&block.transactions, &holed, rules).is_err());
            }
        }
    }
}

mod taproot {
    include!(concat!(env!("OUT_DIR"), "/script_taproot_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        fn parts() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
            let output = "5120712447206d7a5238acc7ff53fbe94a3b64539ad291c7cdbc490b7577e4b17df5";
            let control = "c0ee4fe085983462a184015d1f782d6a5f8b9c2b60130aff050ce221ecf3786592\
                           f224a923cd0021ab202ab139cc56802ddb92dcfc172b9212261a539df79a112a";
            let script = "20387671353e273264c495656e27e39ba899ea8fee3bb69fb2a680e22093447d48ac";
            let bytes = |text| from_hex(text).unwrap();
            (bytes(output), bytes(control), bytes(script))
        }

        #[test]
        fn breaking_any_part_changed_or_cut_is_refused() {
            let (output, control, script) = parts();
            committed_leaf(&output, &control, &script).unwrap();
            for changed in changes(&output, 1) {
                assert!(committed_leaf(&changed, &control, &script).is_err());
            }
            for changed in changes(&control, 1) {
                assert!(committed_leaf(&output, &changed, &script).is_err());
            }
            for changed in changes(&script, 1) {
                assert!(committed_leaf(&output, &control, &changed).is_err());
            }
            for cut in cuts(&output, 1) {
                assert!(committed_leaf(cut, &control, &script).is_err());
            }
            for cut in cuts(&control, 1) {
                assert!(committed_leaf(&output, cut, &script).is_err());
            }
        }
    }
}

mod what_to_sign {
    include!(concat!(env!("OUT_DIR"), "/script_what_to_sign_1.rs"));

    mod tests {
        use bitcoin2050_primitives::{OutPoint, SerializedAmount};
        use bitcoin2050_primitives::{TransactionInput, TransactionOutput, Witness};
        use bitcoin2050_script::sighash::{SIGHASH_DEFAULT, SIGHASH_NONE, TaprootExtension};

        use super::*;

        fn two_inputs() -> Transaction {
            let input = |output_index| TransactionInput {
                previous_output: OutPoint {
                    output_index,
                    ..OutPoint::NULL
                },
                script_sig: vec![],
                sequence: 0,
                witness: Witness::default(),
            };
            let output = TransactionOutput {
                value: SerializedAmount(1),
                script_pubkey: vec![].into(),
            };
            Transaction {
                version: 2,
                inputs: vec![input(0), input(1)],
                outputs: vec![output],
                lock_time: 0,
            }
        }

        fn coins(amounts: [u64; 2]) -> [SpentOutput; 2] {
            amounts.map(|amount_sats| SpentOutput {
                amount_sats,
                script_pubkey: vec![0x51],
            })
        }

        /// What "Before you sign" says of each kind of coin, on the first input.
        #[test]
        fn derived_only_taproot_commits_to_the_amounts_of_the_other_inputs() {
            let transaction = two_inputs();
            let all = i32::from(SIGHASH_ALL);
            let hashes = |amounts| {
                let coins = coins(amounts);
                let digests = TransactionDigests::new(&transaction, &coins).unwrap();
                let legacy = digests.legacy(0, &[0x51], all).unwrap().digest;
                let segwit = digests.segwit_v0(0, &[0x51], all).unwrap().digest;
                let extension = TaprootExtension::default();
                let taproot = digests
                    .taproot(0, SIGHASH_DEFAULT, &extension)
                    .unwrap()
                    .digest;
                (legacy, segwit, taproot)
            };
            let honest = hashes([1_000, 1_000]);
            let lie_about_the_other = hashes([1_000, 9_000_000]);
            assert_eq!(lie_about_the_other.0, honest.0);
            assert_eq!(lie_about_the_other.1, honest.1);
            assert_ne!(lie_about_the_other.2, honest.2);
            let lie_about_its_own = hashes([9_000_000, 1_000]);
            assert_eq!(lie_about_its_own.0, honest.0);
            assert_ne!(lie_about_its_own.1, honest.1);
        }

        /// With `SIGHASH_NONE`, the outputs can change once it is signed.
        #[test]
        fn derived_sighash_none_lets_the_outputs_change() {
            let honest = two_inputs();
            let mut stolen = two_inputs();
            stolen.outputs[0].script_pubkey = vec![0x52].into();
            let coins = coins([1_000, 1_000]);
            let hash_of = |transaction, hash_type: u8| {
                let digests = TransactionDigests::new(transaction, &coins).unwrap();
                digests
                    .segwit_v0(0, &[0x51], i32::from(hash_type))
                    .unwrap()
                    .digest
            };
            assert_eq!(
                hash_of(&stolen, SIGHASH_NONE),
                hash_of(&honest, SIGHASH_NONE)
            );
            assert_ne!(hash_of(&stolen, SIGHASH_ALL), hash_of(&honest, SIGHASH_ALL));
        }

        #[test]
        fn breaking_a_missing_coin_or_input_is_an_error() {
            let transaction = two_inputs();
            let coins = coins([1, 1]);
            assert!(hash_for_p2wpkh(&transaction, &coins[..1], 0, &[0; 20]).is_err());
            assert!(hash_for_p2wpkh(&transaction, &coins, 2, &[0; 20]).is_err());
        }
    }
}
