// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Signatures and keys that are changed or cut, and states that are damaged, missing, of another key or
//! used up: none of them gives a signature, and none is put back.

mod sign {
    include!(concat!(env!("OUT_DIR"), "/shrincs_rs_sign_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        /// One place in so many: a signature has thousands of bytes, and each check costs thousands of
        /// hashes. It shares no factor with the 16 bytes of a hash.
        const STEP: usize = 41;

        #[test]
        fn breaking_a_changed_or_cut_signature_or_key_is_refused() {
            let secret_key = new_key().unwrap();
            let key = secret_key.public_key().to_bytes();
            let signature = sign_stateless(b"message", b"", &secret_key, None).unwrap();
            let signature = signature.as_bytes();
            verify(b"message", signature, b"", &key).unwrap();
            for changed in changes(signature, STEP) {
                assert!(verify(b"message", &changed, b"", &key).is_err());
            }
            for cut in cuts(signature, 1) {
                assert!(verify(b"message", cut, b"", &key).is_err());
            }
            for cut in cuts(&key, 1) {
                assert!(verify(b"message", signature, b"", cut).is_err());
            }
            assert!(verify(b"message", signature, b"login", &key).is_err());
        }
    }
}

mod stateful {
    include!(concat!(env!("OUT_DIR"), "/shrincs_rs_stateful_1.rs"));

    mod tests {
        use std::sync::Mutex;
        use std::thread;

        use super::*;
        use crate::damage::{TestDirectory, changes, cuts};

        fn key_of(number: u8, depth: u8) -> SecretKey {
            let structure = FxmssStructure::new(TreeShape::Unbalanced, depth).unwrap();
            generate_keys(&[number; 48], structure)
        }

        #[test]
        fn passing_the_state_is_ahead_on_the_disk_before_each_signature() {
            let directory = TestDirectory::new("shrincs-ahead");
            let secret_key = key_of(1, 31);
            let mut signer = Signer::create(directory.path(), &secret_key).unwrap();
            let mut states = vec![fs::read(signer.state_path()).unwrap()];
            let mut sizes = Vec::new();
            for _ in 0..3 {
                let signature = signer.sign(b"message", &secret_key).unwrap();
                sizes.push(signature.as_bytes().len());
                let state = fs::read(signer.state_path()).unwrap();
                assert!(!states.contains(&state));
                states.push(state);
            }
            // Each leaf is deeper than the one before.
            assert!(sizes.is_sorted_by(|before, after| before < after));
        }

        #[test]
        fn breaking_a_bad_state_gives_no_signature_and_is_left_as_it_is() {
            let directory = TestDirectory::new("shrincs-damaged");
            let secret_key = key_of(1, 31);
            let mut signer = Signer::create(directory.path(), &secret_key).unwrap();
            let good = fs::read(signer.state_path()).unwrap();
            let longer = [good.as_slice(), &[0]].concat();
            let other = StateRecord::new(&key_of(2, 31))
                .unwrap()
                .to_bytes()
                .to_vec();
            let bad = changes(&good, 1)
                .chain(cuts(&good, 1).map(<[u8]>::to_vec))
                .chain([longer, other]);
            for state in bad {
                fs::write(signer.state_path(), &state).unwrap();
                assert!(signer.sign(b"message", &secret_key).is_err());
                assert_eq!(fs::read(signer.state_path()).unwrap(), state);
            }
            fs::remove_file(signer.state_path()).unwrap();
            assert!(signer.sign(b"message", &secret_key).is_err());
        }

        /// In an unbalanced tree each leaf has its own depth, so two signatures of the same length come
        /// from the same leaf: anyone could then forge.
        fn all_from_different_leaves(mut sizes: Vec<usize>) -> bool {
            let count = sizes.len();
            sizes.sort_unstable();
            sizes.dedup();
            sizes.len() == count
        }

        const THREADS: usize = 4;
        const SIGNATURES_EACH: usize = 16;

        #[test]
        fn breaking_threads_that_share_a_signer_never_share_a_leaf() {
            // A `Signer` that signs through `&self` could be shared without a `Mutex`, and would sign
            // twice with a leaf: this line does not compile then.
            let _: fn(&mut Signer, &[u8], &SecretKey) -> Result<Signature, Box<dyn Error>> =
                Signer::sign;

            let directory = TestDirectory::new("shrincs-threads");
            let secret_key = key_of(1, 127);
            let signer = Mutex::new(Signer::create(directory.path(), &secret_key).unwrap());
            let sign_many = || -> Vec<usize> {
                let sign = |_| {
                    let signature = signer.lock().unwrap().sign(b"message", &secret_key);
                    signature.unwrap().as_bytes().len()
                };
                (0..SIGNATURES_EACH).map(sign).collect()
            };
            let sizes = thread::scope(|scope| {
                let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(sign_many)).collect();
                let sizes = threads.into_iter().map(|thread| thread.join().unwrap());
                sizes.flatten().collect::<Vec<usize>>()
            });
            assert_eq!(sizes.len(), THREADS * SIGNATURES_EACH);
            assert!(all_from_different_leaves(sizes));
        }

        /// Each thread opens the directory by itself, as two programs would.
        #[test]
        fn breaking_two_signers_of_one_directory_never_share_a_leaf() {
            let directory = TestDirectory::new("shrincs-two-signers");
            let secret_key = key_of(1, 127);
            drop(Signer::create(directory.path(), &secret_key).unwrap());
            let sign_many = || -> Vec<usize> {
                let sign = |_| {
                    let mut signer = Signer::open(directory.path()).unwrap();
                    let signature = signer.sign(b"message", &secret_key);
                    signature.unwrap().as_bytes().len()
                };
                (0..SIGNATURES_EACH).map(sign).collect()
            };
            let sizes = thread::scope(|scope| {
                let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(sign_many)).collect();
                let sizes = threads.into_iter().map(|thread| thread.join().unwrap());
                sizes.flatten().collect::<Vec<usize>>()
            });
            assert!(all_from_different_leaves(sizes));
        }

        /// Depth 1: two signatures, and no third.
        #[test]
        fn breaking_a_key_that_is_used_up_signs_no_more() {
            let directory = TestDirectory::new("shrincs-used-up");
            let secret_key = key_of(1, 1);
            let mut signer = Signer::create(directory.path(), &secret_key).unwrap();
            signer.sign(b"one", &secret_key).unwrap();
            signer.sign(b"two", &secret_key).unwrap();
            assert!(signer.sign(b"three", &secret_key).is_err());
        }

        #[test]
        fn breaking_a_second_state_or_one_for_a_changed_key_is_refused() {
            let directory = TestDirectory::new("shrincs-second");
            let secret_key = key_of(1, 31);
            drop(Signer::create(directory.path(), &secret_key).unwrap());
            assert!(Signer::create(directory.path(), &secret_key).is_err());

            let empty = TestDirectory::new("shrincs-changed");
            let mut bytes = secret_key.to_bytes();
            bytes[81] ^= 1;
            let changed = SecretKey::from_bytes(&bytes).unwrap();
            assert!(Signer::create(empty.path(), &changed).is_err());
            assert!(!empty.path().join("state").exists());
        }

        /// What cannot be stored is not signed.
        #[test]
        fn breaking_a_state_that_cannot_be_stored_gives_no_signature() {
            let directory = TestDirectory::new("shrincs-no-room");
            let secret_key = key_of(1, 31);
            let mut signer = Signer::create(directory.path(), &secret_key).unwrap();
            let before = fs::read(signer.state_path()).unwrap();
            // A directory stands where the new state must be written.
            fs::create_dir(directory.path().join("state.new")).unwrap();
            assert!(signer.sign(b"message", &secret_key).is_err());
            assert_eq!(fs::read(signer.state_path()).unwrap(), before);
        }
    }
}
