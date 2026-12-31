// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Blocks, transactions and addresses that do not read, and the change of a payment.

mod first_program {
    include!(concat!(env!("OUT_DIR"), "/first_program_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::cuts;

        /// "Change one digit of the block, whichever you like: the program refuses it."
        #[test]
        fn breaking_any_digit_changed_is_refused() {
            let bytes = from_hex(BLOCK).unwrap();
            let spent_script = from_hex(SPENT_SCRIPT).unwrap();
            assert_eq!(bytes.len(), 490);
            check(&bytes, spent_script.clone()).unwrap();
            for position in 0..bytes.len() {
                for change in (1..16_u8).flat_map(|digit| [digit, digit << 4]) {
                    let mut changed = bytes.clone();
                    changed[position] ^= change;
                    assert!(
                        check(&changed, spent_script.clone()).is_err(),
                        "byte {position}"
                    );
                }
            }
        }

        #[test]
        fn breaking_a_block_cut_short_or_without_payment_is_refused() {
            let bytes = from_hex(BLOCK).unwrap();
            for cut in cuts(&bytes, 1) {
                assert!(check(cut, vec![0x51]).is_err());
            }
            let without_payment = crate::damage::file("block-1.raw");
            assert!(check(&without_payment, vec![0x51]).is_err());
        }

        #[test]
        fn breaking_the_coin_of_somebody_else_is_refused() {
            let bytes = from_hex(BLOCK).unwrap();
            let mut other_key = from_hex(SPENT_SCRIPT).unwrap();
            other_key[1..66].copy_from_slice(&bytes[137..202]);
            assert!(check(&bytes, other_key).is_err());
        }
    }
}

mod many_blocks {
    include!(concat!(env!("OUT_DIR"), "/primitives_many_blocks_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{cuts, file};

        #[test]
        fn breaking_a_block_cut_short_is_an_error() {
            for cut in cuts(&file("block.raw"), 1) {
                assert!(count(cut).is_err());
            }
        }
    }
}

mod a_header {
    include!(concat!(env!("OUT_DIR"), "/primitives_read_a_block_2.rs"));

    mod tests {
        use super::*;
        use crate::damage::file;

        #[test]
        fn breaking_fewer_than_80_bytes_are_an_error() {
            let block = file("block.raw");
            assert!(print_header(&block[..80]).is_ok());
            assert!(print_header(&block[..79]).is_err());
            assert!(print_header(&[]).is_err());
        }
    }
}

mod hashes {
    include!(concat!(env!("OUT_DIR"), "/primitives_hashes_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::file;

        /// CVE-2012-2459: the last transaction twice, and the root is the same.
        #[test]
        fn breaking_a_block_with_its_last_transaction_twice_gives_no_txids() {
            use bitcoin2050_primitives::TransactionEncoding;
            let mut block = Block::decode_exact(&file("block.raw")).unwrap();
            // Three transactions, the last one alone at its level: it is paired with itself.
            let last = block.transactions[1].clone();
            block.transactions.push(last.clone());
            block.header.merkle_root = block.compute_merkle_root().root();
            block.transactions.push(last);
            assert_eq!(block.compute_merkle_root().root(), block.header.merkle_root);
            let bytes = block.encode(TransactionEncoding::WithWitness);
            assert_eq!(txids_of(&bytes), Ok(None));
        }

        #[test]
        fn breaking_other_transactions_than_those_of_the_header_give_no_txids() {
            let changed = crate::damage::last_changed(&file("block.raw"));
            assert_eq!(txids_of(&changed), Ok(None));
            assert!(txids_of(&[]).is_err());
        }
    }
}

mod your_own_bytes {
    include!(concat!(env!("OUT_DIR"), "/primitives_your_own_bytes_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{cuts, file};

        #[test]
        fn breaking_a_message_cut_short_or_with_a_false_count_is_an_error() {
            let mut bytes = file("block.raw")[..80].to_vec();
            bytes.extend([2, 0, 0, 0, 1]);
            bytes.extend([7; 32]);
            assert!(decode(&bytes).is_ok());
            for cut in cuts(&bytes, 1) {
                assert!(decode(cut).is_err());
            }
            // Millions of hashes announced, and one given.
            bytes.splice(84..85, [0xfe, 0xff, 0xff, 0xff, 0x01]);
            assert!(decode(&bytes).is_err());
        }
    }
}

mod write {
    include!(concat!(env!("OUT_DIR"), "/primitives_write_1.rs"));

    mod tests {
        use super::*;

        #[test]
        fn breaking_a_bad_address_makes_no_transaction() {
            for address in [
                "",
                "bc1",
                "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdd",
                "tb1q",
            ] {
                assert!(unsigned_transaction(OutPoint::NULL, &[(address, 1)]).is_err());
            }
        }

        /// Nothing but the caller sees a missing change: the page says so in bold.
        #[test]
        fn neutral_a_payment_without_change_is_built_without_a_word() {
            let address = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
            let transaction = unsigned_transaction(OutPoint::NULL, &[(address, 1)]).unwrap();
            assert_eq!(transaction.outputs.len(), 1);
        }
    }
}
