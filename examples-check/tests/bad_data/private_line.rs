// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Calls on a line where somebody changes what passes, orders whose answer is lost, keys that were changed by mail,
//! and a list of members that nobody can read any more.

use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread;

use bitcoin2050_private_line::{
    CallError, Caller, Door, KnownPeer, OwnKey, Person, new_key_files, serve,
};

use crate::damage::TestDirectory;

/// The keys of two ends, `ana` who calls and `server` who answers.
struct TwoEnds {
    directory: TestDirectory,
    ana: Person,
    server: Person,
}

impl TwoEnds {
    /// `name` is that of the test.
    fn new(name: &str) -> TwoEnds {
        let directory = TestDirectory::new(name);
        let ana = new_key_files(directory.path().join("ana")).unwrap();
        let server = new_key_files(directory.path().join("server")).unwrap();
        TwoEnds {
            directory,
            ana,
            server,
        }
    }

    fn key_of(&self, name: &str) -> OwnKey {
        OwnKey::from_file(self.directory.path().join(format!("{name}.secret"))).unwrap()
    }

    fn caller(&self, purpose: &str) -> Caller {
        Caller::new(purpose, self.key_of("ana"))
    }

    fn door(&self, purpose: &str, people: Vec<Person>) -> Door {
        Door::new(purpose, self.key_of("server"), people).unwrap()
    }
}

/// Answers the calls of `door` with `work`, until the test ends.
fn answer_calls(
    door: Door,
    work: impl Fn(Result<KnownPeer, CallError>) + Send + Sync + 'static,
) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let door = Arc::new(door);
    thread::spawn(move || serve(&listener, &door, move |_address, caller| work(caller)));
    address
}

mod keys {
    include!(concat!(env!("OUT_DIR"), "/private_line_keys_1.rs"));

    mod tests {
        use super::*;
        use crate::damage::{TestDirectory, changes, cuts};

        #[test]
        fn breaking_a_public_key_changed_or_cut_by_mail_is_not_that_of_its_owner() {
            let directory = TestDirectory::new("private-line-mail");
            let till = own_key(directory.path(), "till").unwrap();
            let digits = fingerprint(till.public_key());
            let sent = std::fs::read(directory.path().join("till.public")).unwrap();
            let received = directory.path().join("received.public");
            std::fs::write(&received, &sent).unwrap();
            assert_eq!(checked(&received, &digits).unwrap().key, *till.public_key());
            // Without its line end, it is the same key.
            let key = sent.trim_ascii_end();
            let shorter = cuts(key, 1).map(<[u8]>::to_vec);
            for damaged in changes(&sent, 1).chain(shorter) {
                std::fs::write(&received, damaged).unwrap();
                assert!(checked(&received, &digits).is_err());
            }
        }

        #[test]
        fn neutral_a_key_that_is_there_is_never_written_over() {
            let directory = TestDirectory::new("private-line-again");
            let files = ["till.secret", "till.public"].map(|name| directory.path().join(name));
            let first = own_key(directory.path(), "till").unwrap();
            let before = files.each_ref().map(|path| std::fs::read(path).unwrap());
            let second = own_key(directory.path(), "till").unwrap();
            assert_eq!(first.public_key(), second.public_key());
            assert_eq!(files.map(|path| std::fs::read(path).unwrap()), before);
        }
    }
}

mod cut_or_changed {
    include!(concat!(
        env!("OUT_DIR"),
        "/private_line_cut_or_changed_1.rs"
    ));

    mod tests {
        use std::fs;

        use super::super::TwoEnds;
        use super::*;

        /// More messages than a call of the page has.
        const NEVER: usize = 1_000;
        /// How many messages open a call on the side of Ana, her order after them, and her goodbye.
        const MESSAGES_OF_ANA: usize = 4;

        struct Shop {
            ends: TwoEnds,
            caller: Caller,
            door: Door,
        }

        impl Shop {
            fn new(name: &str) -> Shop {
                let ends = TwoEnds::new(name);
                let caller = ends.caller(PURPOSE);
                let door = ends.door(PURPOSE, vec![ends.ana.clone()]);
                Shop { ends, caller, door }
            }

            /// What Ana gets, then the shop, when this message of each is changed.
            fn outcomes(
                &self,
                of_ana: usize,
                of_the_shop: usize,
            ) -> (Result<(), CallError>, Result<Vec<u8>, CallError>) {
                let (hers, theirs) = UnixStream::pair().unwrap();
                let line_of = |stream, messages_before| Meddled {
                    stream,
                    messages_before,
                };
                thread::scope(|scope| {
                    let sold = scope.spawn(move || sell(line_of(theirs, of_the_shop), &self.door));
                    let ordered = order(line_of(hers, of_ana), &self.caller, &self.ends.server);
                    (ordered, sold.join().unwrap())
                })
            }
        }

        #[test]
        fn breaking_an_order_that_was_changed_is_never_obeyed() {
            let shop = Shop::new("private-line-changed");
            for changed in 0..MESSAGES_OF_ANA {
                let (ordered, sold) = shop.outcomes(changed, NEVER);
                assert!(sold.is_err(), "message {changed} of Ana: {ordered:?}");
            }
        }

        /// A line on which one bit of one message changes, at any place of it.
        struct ChangedAt {
            line: Meddled,
            place: usize,
        }

        impl Read for ChangedAt {
            fn read(&mut self, room: &mut [u8]) -> io::Result<usize> {
                self.line.read(room)
            }
        }

        impl Write for ChangedAt {
            fn write(&mut self, message: &[u8]) -> io::Result<usize> {
                if self.line.messages_before > 0 {
                    return self.line.write(message);
                }
                self.line.messages_before = NEVER;
                let mut changed = message.to_vec();
                changed[self.place] ^= 1;
                self.line.write(&changed)
            }

            fn flush(&mut self) -> io::Result<()> {
                self.line.flush()
            }
        }

        /// Who said the message that is changed.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Speaker {
            Ana,
            Shop,
        }

        impl Shop {
            /// What Ana gets, then the shop, when somebody changes this byte of this message of `speaker`.
            fn errors_of_a_change(
                &self,
                speaker: Speaker,
                message: usize,
                place: usize,
            ) -> (CallError, CallError) {
                let (hers, theirs) = UnixStream::pair().unwrap();
                let line_of = |stream, end: Speaker| ChangedAt {
                    line: Meddled {
                        stream,
                        messages_before: if end == speaker { message } else { NEVER },
                    },
                    place,
                };
                thread::scope(|scope| {
                    let sold = scope.spawn(|| sell(line_of(theirs, Speaker::Shop), &self.door));
                    let ordered =
                        order(line_of(hers, Speaker::Ana), &self.caller, &self.ends.server);
                    (ordered.unwrap_err(), sold.join().unwrap().unwrap_err())
                })
            }
        }

        /// The errors of a row of the table: of the end that receives what was changed, and of the other one.
        fn row_of_the_beginning(page: &str) -> [&str; 2] {
            let mut rows = page.lines().filter_map(|line| line.split_once(" | "));
            let (_, errors) = rows
                .find(|(what, _)| *what == "| changes something while the call begins")
                .unwrap();
            errors.split_once(" | ").unwrap().into()
        }

        fn names(cell: &str, error: &CallError) -> bool {
            let written = format!("{error:?}");
            cell.contains(&format!("`{}`", written.split('(').next().unwrap()))
        }

        /// The messages that open a call: who says it, its number among those of the same end, and its bytes.
        const MESSAGES: [(Speaker, usize, usize); 3] = [
            (Speaker::Ana, 0, 1_225),
            (Speaker::Shop, 0, 9_314),
            (Speaker::Ana, 1, 8_314),
        ];
        /// The bytes of a greeting, and of the choice of a cipher.
        const GREETING: usize = 9;
        /// One place in so many: each one is a whole call.
        const STEP: usize = 409;

        #[test]
        fn breaking_a_beginning_that_was_changed_gives_the_errors_of_the_page() {
            let shop = Shop::new("private-line-beginning");
            let page = fs::read_to_string("../guide/private-line/cut-or-changed.md").unwrap();
            let [of_the_receiver, of_the_other] = row_of_the_beginning(&page);
            for (speaker, message, length) in MESSAGES {
                for place in (0..GREETING).chain((GREETING..length).step_by(STEP)) {
                    let (ana, seller) = shop.errors_of_a_change(speaker, message, place);
                    // The end that receives a wrong secret may see it, or the other one at its next message.
                    let is_shown =
                        [(&ana, &seller), (&seller, &ana)]
                            .iter()
                            .any(|(first, second)| {
                                names(of_the_receiver, first) && names(of_the_other, second)
                            });
                    assert!(
                        is_shown,
                        "{speaker:?}, message {message}, byte {place}: {ana:?}, {seller:?}"
                    );
                }
            }
        }

        #[test]
        fn neutral_a_line_on_which_nobody_stands_carries_the_order() {
            let (ordered, sold) = Shop::new("private-line-alone").outcomes(NEVER, NEVER);
            assert_eq!((ordered, sold), (Ok(()), Ok(b"ten lamps".to_vec())));
        }
    }
}

mod ask_and_answer {
    include!(concat!(
        env!("OUT_DIR"),
        "/private_line_ask_and_answer_1.rs"
    ));

    mod tests {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::mpsc::channel;
        use std::time::Duration;

        use super::super::{TwoEnds, answer_calls};
        use super::*;

        const LONG_ENOUGH: Duration = Duration::from_secs(10);

        #[test]
        fn breaking_an_order_whose_answer_is_lost_is_not_said_a_second_time() {
            let ends = TwoEnds::new("private-line-lost");
            let heard = Arc::new(AtomicUsize::new(0));
            let counter = Arc::clone(&heard);
            let door = ends.door(PURPOSE, vec![ends.ana.clone()]);
            let address = answer_calls(door, move |station| {
                let mut station = station.unwrap();
                station.hear("restart").unwrap();
                counter.fetch_add(1, Ordering::SeqCst);
                // Its computer stops, once it has heard the order.
                drop(station);
            });
            let station = ends.caller(PURPOSE);
            let outcome =
                restart_or_try_again(&station, &address.to_string(), &ends.server, b"order 7");
            assert_eq!(outcome, Err(CallError::Cut));
            assert_eq!(heard.load(Ordering::SeqCst), 1);
        }

        #[test]
        fn inverse_an_order_that_nobody_heard_leaves_once_more() {
            let ends = TwoEnds::new("private-line-unheard");
            let (sender, reasons) = channel();
            let address = answer_calls(ends.door(PURPOSE, Vec::new()), move |station| {
                sender.send(station.map(drop)).unwrap();
            });
            let station = ends.caller(PURPOSE);
            let outcome =
                restart_or_try_again(&station, &address.to_string(), &ends.server, b"order 7");
            assert_eq!(outcome, Err(CallError::Refused));
            for _ in 0..2 {
                let reason = reasons.recv_timeout(LONG_ENOUGH).unwrap();
                assert_eq!(reason, Err(CallError::NotInTheList(ends.ana.key)));
            }
            assert!(reasons.try_recv().is_err());
        }
    }
}

mod how_long_to_wait {
    include!(concat!(
        env!("OUT_DIR"),
        "/private_line_how_long_to_wait_3.rs"
    ));

    mod tests {
        use std::sync::mpsc::channel;

        use super::super::{TwoEnds, answer_calls};
        use super::*;

        const PURPOSE: &str = "measures v1";

        /// The other end waits for the order before its second measure: both speak on one call.
        #[test]
        fn passing_a_program_speaks_and_listens_in_turn() {
            let ends = TwoEnds::new("private-line-turns");
            let door = ends.door(PURPOSE, vec![ends.ana.clone()]);
            let address = answer_calls(door, |station| {
                let mut station = station.unwrap();
                station.say("measure", b"21.5").unwrap();
                let order = station.hear("order").unwrap();
                station.say("measure", &order).unwrap();
                station.hang_up().unwrap();
            });
            let (sender, orders) = channel();
            sender.send(b"again".to_vec()).unwrap();
            let line = ends
                .caller(PURPOSE)
                .call(&address.to_string(), &ends.server)
                .unwrap();
            let measures = talk(line, &orders).unwrap();
            assert_eq!(measures, [b"21.5".to_vec(), b"again".to_vec()]);
        }
    }
}

mod who_may_call {
    include!(concat!(env!("OUT_DIR"), "/private_line_who_may_call_2.rs"));

    mod tests {
        use std::time::Duration;

        use super::super::{TwoEnds, answer_calls};
        use super::*;

        const PURPOSE: &str = "members v1";

        #[test]
        fn passing_a_member_comes_in_under_the_name_of_the_list() {
            let ends = TwoEnds::new("private-line-member");
            let names = HashMap::from([(ends.ana.key.to_bytes().to_vec(), "Ana".to_owned())]);
            let door = open(ends.key_of("server"), Arc::new(RwLock::new(names))).unwrap();
            let address = answer_calls(door, |member| {
                let mut member = member.unwrap();
                let name = member.person().name.clone();
                member.say("your name", name.as_bytes()).unwrap();
                member.hang_up().unwrap();
            });
            let mut line = ends
                .caller(PURPOSE)
                .call(&address.to_string(), &ends.server)
                .unwrap();
            assert_eq!(line.hear("your name").unwrap(), b"Ana");
            line.hang_up().unwrap();
        }

        /// Nobody knows then whether she is a member: she is not told that she is refused.
        #[test]
        fn breaking_a_list_that_cannot_be_read_refuses_nobody() {
            let ends = TwoEnds::new("private-line-list");
            let members: Members = Arc::default();
            let also_theirs = Arc::clone(&members);
            let broken = std::thread::spawn(move || {
                let _held = also_theirs.write().unwrap();
                panic!("the thread that changes the list stops in the middle");
            });
            assert!(broken.join().is_err());
            let door = open(ends.key_of("server"), members).unwrap();
            let address = answer_calls(door, |member| {
                assert!(matches!(member, Err(CallError::ListNotRead { .. })));
            });
            let ana = ends.caller(PURPOSE);
            ana.prepare().unwrap();
            let outcome = ana
                .within(Duration::from_secs(1))
                .call(&address.to_string(), &ends.server);
            assert_eq!(outcome.map(drop), Err(CallError::HungUpAtTheDoor));
        }
    }
}
