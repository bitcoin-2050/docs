// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Keys, signatures, commitments and extended keys with each bit changed, or cut at each length.

mod sign {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_sign_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::cuts;

        /// Every copy of `bytes` with one bit changed.
        fn each_bit_changed(bytes: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
            (0..8 * bytes.len()).map(|bit| {
                let mut changed = bytes.to_vec();
                changed[bit / 8] ^= 1 << (bit % 8);
                changed
            })
        }

        #[test]
        fn breaking_a_changed_or_cut_key_or_signature_is_refused() {
            let secret_key = new_key().unwrap();
            let key = secret_key.public_key().to_bytes();
            let signature = secret_key.sign(b"message", &[0; 32]).unwrap();
            check(&key, b"message", &signature).unwrap();
            for changed in each_bit_changed(&signature) {
                assert!(check(&key, b"message", &changed).is_err());
            }
            for changed in each_bit_changed(&key) {
                assert!(check(&changed, b"message", &signature).is_err());
            }
            for cut in cuts(&signature, 1) {
                assert!(check(&key, b"message", cut).is_err());
            }
            for cut in cuts(&key, 1) {
                assert!(check(cut, b"message", &signature).is_err());
            }
            assert!(check(&key, b"", &signature).is_err());
        }

        #[test]
        fn neutral_a_message_of_no_byte_is_a_message() {
            let secret_key = new_key().unwrap();
            let signature = secret_key.sign(b"", &[0; 32]).unwrap();
            check(&secret_key.public_key().to_bytes(), b"", &signature).unwrap();
        }
    }
}

mod many {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_many_1.rs"));

    mod tests {
        use super::*;

        fn signed(secret_key: &SecretKey, count: usize) -> Vec<Received> {
            let message = b"one message for all".to_vec();
            let signature = secret_key.sign(&message, &[0; 32]).unwrap().to_vec();
            let one = || Received {
                message: message.clone(),
                signature: signature.clone(),
            };
            std::iter::repeat_with(one).take(count).collect()
        }

        /// Small and large batches do not take the same way.
        #[test]
        fn breaking_a_bad_signature_is_named_wherever_it_is() {
            let secret_key = SecretKey::from_bytes(&[1; 66]).unwrap();
            let key = secret_key.public_key();
            for count in [10, 100] {
                let mut received = signed(&secret_key, count);
                check_all(key, &received).unwrap();
                for place in (0..count).step_by(9) {
                    let good = received[place].signature.clone();
                    received[place].signature[130] ^= 1;
                    let refusal = check_all(key, &received).unwrap_err();
                    assert!(
                        matches!(refusal, BatchError::InvalidSignature { index, .. } if index == place)
                    );
                    received[place].signature.clear();
                    let refusal = check_all(key, &received).unwrap_err();
                    assert!(
                        matches!(refusal, BatchError::InvalidSignature { index, .. } if index == place)
                    );
                    received[place].signature = good;
                }
            }
        }

        #[test]
        fn breaking_nothing_to_verify_is_not_a_success() {
            let secret_key = SecretKey::from_bytes(&[1; 66]).unwrap();
            let refusal = check_all(secret_key.public_key(), &[]).unwrap_err();
            assert!(matches!(refusal, BatchError::Empty));
        }
    }
}

mod commitments {
    include!(concat!(
        env!("OUT_DIR"),
        "/p521_schnorr_rs_commitments_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        #[test]
        fn breaking_other_keys_and_other_data_do_not_match() {
            let owner = SecretKey::from_bytes(&[1; 66]).unwrap();
            let internal_key = owner.public_key().to_bytes();
            let key = owner.public_key().commit(b"terms").unwrap().to_bytes();
            check_promise(&key, &internal_key, b"terms").unwrap();
            for data in [&b""[..], b"term", b"terms "] {
                assert!(check_promise(&key, &internal_key, data).is_err());
            }
            assert!(check_promise(&internal_key, &key, b"terms").is_err());
            for changed in changes(&key, 1) {
                assert!(check_promise(&changed, &internal_key, b"terms").is_err());
            }
            for changed in changes(&internal_key, 1) {
                assert!(check_promise(&key, &changed, b"terms").is_err());
            }
            for cut in cuts(&key, 1) {
                assert!(check_promise(cut, &internal_key, b"terms").is_err());
                assert!(check_promise(&key, cut, b"terms").is_err());
            }
        }
    }
}

mod key_tree {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_key_tree_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::cuts;

        #[test]
        fn breaking_seeds_and_accounts_that_make_no_sense_are_refused() {
            for length in [0, 1, 31, 65] {
                assert!(account(&vec![7; length]).is_err());
            }
            let good = account(&[7; 32]).unwrap().to_public().to_bytes().unwrap();
            assert_ne!(
                key_of_address(&good, 0).unwrap(),
                key_of_address(&good, 1).unwrap()
            );
            assert!(key_of_address(&good, 1 << 31).is_err());
            for cut in cuts(&good, 1) {
                assert!(key_of_address(cut, 0).is_err());
            }
            // The six bytes of the format, and the one that says public or secret.
            for place in 0..7 {
                let mut changed = good;
                changed[place] ^= 1;
                assert!(key_of_address(&changed, 0).is_err());
            }
        }
    }
}

mod in_place {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_safety_1.rs"));

    mod tests {
        use super::*;

        #[test]
        fn breaking_bytes_that_are_no_secret_key_leave_no_key() {
            assert_eq!(read_in_place(&[0; 66]).unwrap_err(), SecretKeyError::Zero);
            assert!(read_in_place(&[0xff; 66]).is_err());
            for length in [0, 1, 65, 67] {
                let refusal = read_in_place(&vec![1; length]).unwrap_err();
                assert_eq!(refusal, SecretKeyError::WrongLength { length });
            }
        }
    }
}

mod joint {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_joint_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_p521_schnorr::musig2::{
            CombineError, GroupError, SessionError, ShareError,
        };

        const MESSAGE: &[u8] = b"we both agree";

        fn secret_key(number: u8) -> SecretKey {
            let mut bytes = [0; 66];
            bytes[65] = number;
            SecretKey::from_bytes(&bytes).unwrap()
        }

        /// Both rounds between two members, but for the change that `on_the_way` makes to what they send.
        fn signature_with(
            on_the_way: impl Fn(&mut [PublicNonce; 2], &mut [SignatureShare; 2]),
        ) -> Result<[u8; 131], Box<dyn Error>> {
            let (alice, bob) = (secret_key(1), secret_key(2));
            let keys = [*alice.public_key(), *bob.public_key()];
            let group = Group::from_keys(&keys)?;
            let (first, second) = (
                draw_nonce(&alice, &group, MESSAGE)?,
                draw_nonce(&bob, &group, MESSAGE)?,
            );
            let sent = [first.public_nonce(), second.public_nonce()];
            let mut shares = [
                make_share(&alice, first, &group, &sent, MESSAGE)?,
                make_share(&bob, second, &group, &sent, MESSAGE)?,
            ];
            let mut received = sent;
            on_the_way(&mut received, &mut shares);
            let signature = Session::start(&group, &received, MESSAGE)?.combine(&shares)?;
            group.public_key().verify(MESSAGE, &signature)?;
            Ok(signature)
        }

        #[test]
        fn passing_two_members_sign_together() {
            signature_with(|_, _| {}).unwrap();
        }

        #[test]
        fn breaking_a_changed_share_names_its_member() {
            for bit in 0..8 * 66 {
                let refusal = signature_with(|_, shares| {
                    let mut bytes = shares[1].to_bytes();
                    bytes[bit / 8] ^= 1 << (bit % 8);
                    shares[1] = SignatureShare::from_bytes(bytes);
                });
                let refusal = refusal.unwrap_err();
                assert!(matches!(
                    refusal.downcast_ref(),
                    Some(
                        CombineError::ShareInvalid { index: 1 }
                            | CombineError::ShareNotBelowOrder { index: 1 }
                    )
                ));
            }
        }

        #[test]
        fn breaking_a_changed_nonce_makes_no_signature() {
            for place in 0..132 {
                let refusal = signature_with(|nonces, _| {
                    let mut bytes = nonces[1].to_bytes();
                    bytes[place] ^= 1;
                    nonces[1] = PublicNonce::from_bytes(bytes);
                });
                assert!(refusal.is_err(), "{place}");
            }
            let refusal = signature_with(|nonces, _| nonces[1] = nonces[0]).unwrap_err();
            assert_eq!(
                refusal.downcast_ref(),
                Some(&SessionError::DuplicatePublicNonce { index: 1 })
            );
        }

        /// The one mistake that gives the key away.
        #[test]
        fn breaking_a_nonce_does_not_sign_twice() {
            let (alice, bob) = (secret_key(1), secret_key(2));
            let keys = [*alice.public_key(), *bob.public_key()];
            let group = Group::from_keys(&keys).unwrap();
            let mut nonce = draw_nonce(&alice, &group, MESSAGE).unwrap();
            let other = draw_nonce(&bob, &group, MESSAGE).unwrap();
            let nonces = [nonce.public_nonce(), other.public_nonce()];
            let session = Session::start(&group, &nonces, MESSAGE).unwrap();
            session.sign_share(&mut nonce, &alice).unwrap();
            let refusal = session.sign_share(&mut nonce, &alice).unwrap_err();
            assert!(matches!(refusal, ShareError::NonceAlreadyUsed));
        }

        #[test]
        fn breaking_a_group_of_one_or_with_the_same_key_twice_is_refused() {
            let key = *secret_key(1).public_key();
            for (keys, expected) in [
                (vec![], GroupError::TooFewMembers),
                (vec![key], GroupError::TooFewMembers),
                (vec![key, key], GroupError::DuplicateKey { index: 1 }),
            ] {
                assert_eq!(Group::from_keys(&keys).unwrap_err(), expected);
            }
        }
    }
}

mod adaptor {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_adaptor_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{changes, cuts};

        fn key_of(number: u8) -> SecretKey {
            let mut bytes = [0; 66];
            bytes[65] = number;
            SecretKey::from_bytes(&bytes).unwrap()
        }

        #[test]
        fn breaking_a_pre_signature_that_is_not_what_was_agreed_gives_nothing() {
            let (signer, secret, other) = (key_of(1), key_of(2), key_of(3));
            let signer_key = signer.public_key();
            let good = signer
                .presign(b"payment", secret.public_key(), &[7; 32])
                .unwrap()
                .to_bytes();
            complete(&good, signer_key, b"payment", &secret).unwrap();

            assert!(complete(&good, signer_key, b"paymenT", &secret).is_err());
            assert!(complete(&good, signer_key, b"payment", &other).is_err());
            assert!(complete(&good, other.public_key(), b"payment", &secret).is_err());
            for changed in changes(&good, 1) {
                assert!(complete(&changed, signer_key, b"payment", &secret).is_err());
            }
            for cut in cuts(&good, 1) {
                assert!(complete(cut, signer_key, b"payment", &secret).is_err());
            }
        }

        #[test]
        fn breaking_another_signature_does_not_give_the_secret() {
            let (signer, secret) = (key_of(1), key_of(2));
            let point = secret.public_key();
            let pre_signature = signer.presign(b"payment", point, &[7; 32]).unwrap();
            let ordinary = signer.sign(b"payment", &[7; 32]).unwrap();
            assert!(pre_signature.extract(point, &ordinary).is_err());
        }
    }
}

mod threshold {
    include!(concat!(env!("OUT_DIR"), "/p521_schnorr_rs_threshold_1.rs"));

    mod tests {
        use super::*;
        use bitcoin2050_p521_schnorr::frost::{
            AcceptError, CombineError, PublicNonce, SessionError, ShareError,
        };

        const MESSAGE: &[u8] = b"two of us agree";

        fn dealer_keys() -> [SecretKey; 2] {
            [5, 6].map(|number| {
                let mut bytes = [0; 66];
                bytes[65] = number;
                SecretKey::from_bytes(&bytes).unwrap()
            })
        }

        /// The members 1 and 2 of three sign, but for the change that `on_the_way` makes to what they
        /// send.
        fn signature_with(
            on_the_way: impl Fn(&mut [Signer; 2], &mut [SignatureShare; 2]),
        ) -> Result<[u8; 131], Box<dyn Error>> {
            let dealer_keys = dealer_keys();
            let commitment = dealer_keys.each_ref().map(|key| *key.public_key());
            let group = Group::from_commitment(&commitment)?;
            let first = give_a_part(&dealer_keys, &group, 1)?;
            let second = give_a_part(&dealer_keys, &group, 2)?;
            let (first_nonce, first_sent) = draw_nonce(&first)?;
            let (second_nonce, second_sent) = draw_nonce(&second)?;
            let mut signers = [first_sent, second_sent];
            let mut shares = [
                make_share(&first, first_nonce, &group, &signers, MESSAGE)?,
                make_share(&second, second_nonce, &group, &signers, MESSAGE)?,
            ];
            on_the_way(&mut signers, &mut shares);
            let signature = Session::start(&group, &signers, MESSAGE)?.combine(&shares)?;
            group.public_key().verify(MESSAGE, &signature)?;
            Ok(signature)
        }

        #[test]
        fn passing_two_members_of_three_sign() {
            signature_with(|_, _| {}).unwrap();
        }

        #[test]
        fn breaking_a_changed_share_names_its_signer() {
            for bit in 0..8 * 66 {
                let refusal = signature_with(|_, shares| {
                    let mut bytes = shares[1].to_bytes();
                    bytes[bit / 8] ^= 1 << (bit % 8);
                    shares[1] = SignatureShare::from_bytes(bytes);
                });
                let refusal = refusal.unwrap_err();
                assert!(matches!(
                    refusal.downcast_ref(),
                    Some(
                        CombineError::ShareInvalid { index: 1 }
                            | CombineError::ShareNotBelowOrder { index: 1 }
                    )
                ));
            }
        }

        #[test]
        fn breaking_a_changed_nonce_makes_no_signature() {
            for place in 0..132 {
                let refusal = signature_with(|signers, _| {
                    let mut bytes = signers[1].public_nonce.to_bytes();
                    bytes[place] ^= 1;
                    signers[1].public_nonce = PublicNonce::from_bytes(bytes);
                });
                assert!(refusal.is_err(), "{place}");
            }
            let refusal = signature_with(|signers, _| signers.swap(0, 1)).unwrap_err();
            assert!(matches!(
                refusal.downcast_ref(),
                Some(SessionError::OutOfOrder { .. })
            ));
        }

        #[test]
        fn breaking_a_part_that_does_not_match_is_refused() {
            let keys = dealer_keys();
            let commitment = keys.each_ref().map(|key| *key.public_key());
            let group = Group::from_commitment(&commitment).unwrap();
            let [first, second] = dealer_keys();
            // The sum of both keys, which is the part of the member 1, would be the same.
            let refusal = give_a_part(&[second, first], &group, 2).err().unwrap();
            assert_eq!(refusal.downcast_ref(), Some(&AcceptError::DoesNotMatch));
            assert!(give_a_part(&keys, &group, 0).is_err());
        }

        #[test]
        fn breaking_a_nonce_signs_once() {
            let keys = dealer_keys();
            let commitment = keys.each_ref().map(|key| *key.public_key());
            let group = Group::from_commitment(&commitment).unwrap();
            let shares = [1, 2].map(|number| give_a_part(&keys, &group, number).unwrap());
            let (mut nonce, first) = draw_nonce(&shares[0]).unwrap();
            let (_, second) = draw_nonce(&shares[1]).unwrap();
            let signers = [first, second];
            let session = Session::start(&group, &signers, MESSAGE).unwrap();
            session.sign_share(&mut nonce, &shares[0]).unwrap();
            let refusal = session.sign_share(&mut nonce, &shares[0]).err();
            assert_eq!(refusal, Some(ShareError::NonceAlreadyUsed));
        }
    }
}
