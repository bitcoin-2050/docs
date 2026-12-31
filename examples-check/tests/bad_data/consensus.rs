// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Headers that were changed, and blocks out of their place.

mod check_a_header {
    include!(concat!(env!("OUT_DIR"), "/consensus_check_a_header_1.rs"));

    mod tests {
        use super::*;

        #[test]
        fn breaking_a_changed_header_is_refused_and_the_chain_does_not_move() {
            let now = UnixTimeSeconds::new(1_800_000_000);
            let mut chain = Chain::starting_at(&header(HEADERS[0]).unwrap());
            let good = HEADERS[1];
            for position in 0..good.len() {
                let mut digits = good.as_bytes().to_vec();
                digits[position] = if digits[position] == b'0' { b'1' } else { b'0' };
                let changed = header(std::str::from_utf8(&digits).unwrap()).unwrap();
                assert!(chain.accept(&changed, now).is_err(), "digit {position}");
                assert_eq!(chain.ancestors.len(), 1);
            }
            chain.accept(&header(good).unwrap(), now).unwrap();
        }

        #[test]
        fn breaking_a_header_cut_short_does_not_read() {
            for length in 0..HEADERS[1].len() {
                assert!(header(&HEADERS[1][..length]).is_err(), "{length} digits");
            }
        }
    }
}

mod why_refused {
    include!(concat!(env!("OUT_DIR"), "/consensus_why_refused_2.rs"));

    mod tests {
        use bitcoin2050_consensus::{
            BlockHeight, ContextError, HeaderRuleViolation, UnixTimeSeconds,
        };

        use super::*;

        /// A header from the future is never remembered as invalid, nor is a hole of ours.
        #[test]
        fn breaking_only_a_broken_rule_is_refused_for_good() {
            let too_new = HeaderRuleViolation::TimeTooFarAhead {
                time: u32::MAX,
                current_time: UnixTimeSeconds::new(0),
            };
            let zero_target = HeaderRuleViolation::ZeroTarget { bits: 0 };
            let hole = ContextError::MissingAncestor {
                height: BlockHeight::new(1),
            };
            let decided = |error| decide(&error);
            assert!(matches!(
                decided(HeaderCheckError::Invalid(too_new)),
                Decision::TryLater
            ));
            assert!(matches!(
                decided(HeaderCheckError::Invalid(zero_target)),
                Decision::RefuseForGood
            ));
            assert!(matches!(
                decided(HeaderCheckError::Context(hole)),
                Decision::LookAtMyChain
            ));
        }
    }
}
