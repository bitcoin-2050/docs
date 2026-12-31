// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Transactions that depend on nothing that exists, fees that nobody can pay, clusters too large.

mod best_order {
    include!(concat!(env!("OUT_DIR"), "/mempool_cluster_best_order_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_mempool_cluster::{FeeRateError, GraphError};

        fn waiting(fee_sats: i64, weight_units: i64, parents: &[usize]) -> Waiting {
            Waiting {
                fee_sats,
                weight_units,
                parents: parents.to_vec(),
            }
        }

        fn refusal_of(list: &[Waiting]) -> Box<dyn Error> {
            best_groups(list).unwrap_err()
        }

        #[test]
        fn breaking_parents_that_make_no_sense_are_refused() {
            let itself = refusal_of(&[waiting(200, 800, &[0])]);
            assert!(matches!(
                itself.downcast_ref(),
                Some(GraphError::SelfDependency { .. })
            ));
            let absent = refusal_of(&[waiting(200, 800, &[7])]);
            assert!(matches!(
                absent.downcast_ref(),
                Some(GraphError::UnknownParent { .. })
            ));
            let too_far = refusal_of(&[waiting(200, 800, &[usize::MAX])]);
            assert!(matches!(
                too_far.downcast_ref(),
                Some(GraphError::PositionOutOfRange { .. })
            ));
            let each_other = refusal_of(&[waiting(200, 800, &[1]), waiting(200, 800, &[0])]);
            assert!(matches!(
                each_other.downcast_ref(),
                Some(GraphError::DependencyCycle { .. })
            ));
        }

        #[test]
        fn breaking_fees_and_weights_that_no_transaction_has_are_refused() {
            for weight_units in [i64::MIN, -1, 0, i64::MAX] {
                let refusal = refusal_of(&[waiting(200, weight_units, &[])]);
                assert_eq!(
                    refusal.downcast_ref(),
                    Some(&FeeRateError::WeightOutOfRange { weight_units })
                );
            }
            for fee_sats in [i64::MIN, i64::MAX] {
                let refusal = refusal_of(&[waiting(fee_sats, 800, &[])]);
                assert_eq!(
                    refusal.downcast_ref(),
                    Some(&FeeRateError::FeeOutOfRange { fee_sats })
                );
            }
        }

        #[test]
        fn breaking_a_cluster_of_more_than_64_is_refused() {
            let chain = |count: usize| -> Vec<Waiting> {
                (0..count)
                    .map(|place| waiting(100, 400, &Vec::from_iter(place.checked_sub(1))))
                    .collect()
            };
            assert!(best_groups(&chain(64)).is_ok());
            assert!(matches!(
                refusal_of(&chain(65)).downcast_ref(),
                Some(GraphError::PositionOutOfRange { index: 64 })
            ));
        }

        #[test]
        fn neutral_no_transaction_gives_no_group() {
            assert!(best_groups(&[]).unwrap().is_empty());
        }
    }
}

mod fill_a_block {
    include!(concat!(env!("OUT_DIR"), "/mempool_cluster_best_order_2.rs"));

    mod tests {
        use super::*;

        #[test]
        fn neutral_too_little_room_takes_nothing() {
            let pays = FeeAndWeight::transaction(9_000, 600).unwrap();
            let taken = |room| fill_block(&[(pays, &[])], room).unwrap().transactions.len();
            assert_eq!(taken(0), 0);
            assert_eq!(taken(599), 0);
            assert_eq!(taken(600), 1);
            assert!(fill_block(&[], 600).unwrap().transactions.is_empty());
        }

        /// A room below zero is a subtraction gone wrong in the caller, not a full block.
        #[test]
        fn breaking_a_room_below_zero_is_refused() {
            for most_weight_units in [-1, i64::MIN] {
                assert_eq!(
                    fill_block(&[], most_weight_units).unwrap_err(),
                    FillBlockError::NegativeRoom { most_weight_units }
                );
            }
        }
    }
}

mod compare {
    include!(concat!(env!("OUT_DIR"), "/mempool_cluster_compare_1.rs"));

    mod tests {
        use super::*;

        fn alone(fee_sats: i64, weight_units: i64) -> DependencyGraph {
            let pays = FeeAndWeight::transaction(fee_sats, weight_units).unwrap();
            DependencyGraph::of_list(&[(pays, &[])]).unwrap()
        }

        #[test]
        fn breaking_the_same_or_less_is_never_better() {
            let before = alone(5_000, 600);
            assert!(!is_better(&before, &before).unwrap());
            assert!(!is_better(&before, &alone(4_999, 600)).unwrap());
            let nothing = DependencyGraph::of_list(&[]).unwrap();
            assert!(!is_better(&before, &nothing).unwrap());
        }

        #[test]
        fn inverse_what_is_better_one_way_is_worse_the_other() {
            let (less, more) = (alone(5_000, 600), alone(6_000, 600));
            assert!(is_better(&less, &more).unwrap());
            assert!(!is_better(&more, &less).unwrap());
        }
    }
}
