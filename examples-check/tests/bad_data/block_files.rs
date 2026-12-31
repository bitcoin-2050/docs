// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Directories of a node with files that are cut, empty or missing.

mod go_through_the_chain {
    include!(concat!(
        env!("OUT_DIR"),
        "/block_files_go_through_the_chain_1.rs"
    ));

    mod tests {
        use super::*;
        use crate::damage::TestDirectory;

        /// The files of the examples have a hole: their blocks are not given as a whole chain.
        #[test]
        fn breaking_a_chain_with_a_hole_is_refused_and_not_counted() {
            let error = go_through(Path::new("blocks")).unwrap_err();
            assert!(
                error.to_string().starts_with("the chain stops at block 2"),
                "{error}"
            );
        }

        #[test]
        fn breaking_a_folder_without_blocks_says_which_folder_to_give() {
            let directory = TestDirectory::new("no-blocks");
            let error = go_through(directory.path()).unwrap_err();
            assert!(error.to_string().contains("no blk*.dat file"), "{error}");
        }
    }
}

mod go_through_the_pieces {
    include!(concat!(
        env!("OUT_DIR"),
        "/block_files_go_through_the_chain_2.rs"
    ));

    mod tests {
        use std::fs;

        use super::*;
        use crate::damage::{TestDirectory, write_as_a_stopped_node};

        #[test]
        fn passing_the_directory_of_the_examples_is_in_two_pieces() {
            let mut pieces = go_through_the_pieces(Path::new("blocks")).unwrap();
            pieces.sort_unstable();
            assert_eq!(pieces, [1, 3]);
        }

        /// A cut file never stops the others from being read, whatever its size.
        #[test]
        fn breaking_a_file_cut_anywhere_leaves_the_blocks_before_the_cut() {
            let directory = TestDirectory::with_blocks("go-through");
            let file = directory.path().join("blk00001.dat");
            let whole = fs::read(&file).unwrap();
            for size in (0..whole.len()).step_by(13) {
                write_as_a_stopped_node(&file, &whole[..size]);
                let pieces = go_through_the_pieces(directory.path()).unwrap();
                let block_count: usize = pieces.iter().sum();
                assert!(
                    (2..=4).contains(&block_count),
                    "{size} bytes: {block_count} blocks"
                );
            }
        }

        #[test]
        fn breaking_no_directory_or_a_damaged_key_is_an_error() {
            assert!(go_through_the_pieces(Path::new("no-such-directory")).is_err());
            let directory = TestDirectory::with_blocks("damaged-key");
            for size in [0, 7, 9] {
                fs::write(directory.path().join("xor.dat"), vec![1; size]).unwrap();
                assert!(go_through_the_pieces(directory.path()).is_err());
            }
        }

        #[test]
        fn neutral_an_empty_directory_holds_no_block() {
            let directory = TestDirectory::new("empty-blocks");
            assert_eq!(
                go_through_the_pieces(directory.path()).unwrap(),
                Vec::<usize>::new()
            );
        }
    }
}

mod damaged_files {
    include!(concat!(env!("OUT_DIR"), "/block_files_damaged_files_1.rs"));

    mod tests {
        use std::fs;

        use super::*;
        use crate::damage::{TestDirectory, write_as_a_stopped_node};

        #[test]
        fn breaking_every_file_cut_inside_a_block_is_counted_as_damaged() {
            let directory = TestDirectory::with_blocks("damaged-files");
            let file = directory.path().join("blk00000.dat");
            let whole = fs::read(&file).unwrap();
            for size in 0..whole.len() {
                write_as_a_stopped_node(&file, &whole[..size]);
                // Two sizes end between two blocks: the file is then said to be complete.
                let ends_between_blocks = [0, 8 + 490].contains(&size);
                let expected = usize::from(!ends_between_blocks);
                assert_eq!(report(directory.path()).unwrap(), expected, "{size} bytes");
            }
        }
    }
}
