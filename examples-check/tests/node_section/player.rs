// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

//! Plays the commands of a page, in one shell, with a home directory of their own.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::programs;
use crate::shown::{Step, is_as_shown, pages, steps_of};

/// A page that hangs is stopped then. The longest takes some 18 seconds with a node built to be fast; three minutes were too few with one that is not, on a busy
/// machine: two pages have blocks to find.
const LONGEST_PAGE: Duration = Duration::from_secs(600);
const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(50);
/// The ports that the pages name: that of the commands, that of the notifications, that of the figures. Another program of this machine may
/// hold them: a page is played on others.
const NAMED_PORTS: [&str; 3] = ["18443", "28332", "9332"];
/// The orders that make blocks. On regtest, a block takes two tries. Anywhere else, on a signet or on a chain of one's own, it takes millions, at the lowest
/// difficulty there is. A machine whose owner forbids that work, a rented one most often, sets [`NO_MINING_HERE`]: a page that has such an order is not played
/// there, and the test says so.
const ORDERS_THAT_MAKE_BLOCKS: [&str; 4] = [
    "-generate",
    "generatetoaddress",
    "generatetodescriptor",
    "generateblock",
];
const ON_REGTEST: &str = "-regtest";
/// Those that take millions of tries on whatever chain: the first block of a new one, and the work of a header.
const LONG_WORKS: [&str; 2] = ["newchain", "grind"];
const NO_MINING_HERE: &str = "NO_MINING_HERE";
/// What the reader types when a page asks for a password.
const TYPED: &str = "nine words that nobody could guess about you\n";

struct PlayedPage {
    directory: PathBuf,
    /// Those it is played on, in the order of [`NAMED_PORTS`].
    ports: [String; NAMED_PORTS.len()],
}

impl PlayedPage {
    fn new(name: &str) -> PlayedPage {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("node-{name}"));
        if directory.exists() {
            fs::remove_dir_all(&directory).unwrap();
        }
        for part in ["home", "programs", "results"] {
            fs::create_dir_all(directory.join(part)).unwrap();
        }
        programs::put_in_the_way(&directory.join("programs"));
        PlayedPage {
            directory,
            ports: free_ports(),
        }
    }

    /// That of the commands.
    fn rpc_port(&self) -> &str {
        &self.ports[0]
    }

    /// `commands`, with the ports that it is played on in the place of those that it names.
    fn on_its_ports(&self, commands: &str) -> String {
        let mut played = commands.to_owned();
        for (named, port) in NAMED_PORTS.iter().zip(&self.ports) {
            played = played.replace(named, port);
        }
        played
    }

    /// The other way: what was `printed`, as the page shows it.
    fn on_the_named_ports(&self, printed: &str) -> String {
        let mut shown = printed.to_owned();
        for (named, port) in NAMED_PORTS.iter().zip(&self.ports) {
            shown = shown.replace(port, named);
        }
        shown
    }

    fn result(&self, step_number: usize, kind: &str) -> String {
        let file = self.directory.join(format!("results/{step_number}.{kind}"));
        fs::read_to_string(file).unwrap_or_default()
    }

    /// The whole page as one script. It ends by killing its own group, the node included: nothing
    /// that a page starts outlives it.
    fn script(&self, steps: &[Step]) -> String {
        let mut script = String::from("cd \"$HOME\"\n");
        script.push_str("trap 'echo \"$BASH_COMMAND\" >> \"$RESULTS/$step.failed\"' ERR\n");
        for (number, step) in (1..).zip(steps) {
            let commands = self.on_its_ports(&step.commands);
            write!(
                script,
                "step={number}\n{{\n{commands}}} > \"$RESULTS/$step.printed\" 2>&1\n"
            )
            .unwrap();
        }
        script.push_str("touch \"$RESULTS/finished\"\nkill -KILL 0\n");
        script
    }

    fn play(&self, steps: &[Step]) {
        let script = self.directory.join("page.sh");
        fs::write(&script, self.script(steps)).unwrap();
        let typed = self.directory.join("typed");
        fs::write(&typed, TYPED.repeat(steps.len())).unwrap();
        let path = format!(
            "{}:{}",
            self.directory.join("programs").display(),
            std::env::var("PATH").unwrap()
        );
        let mut shell = Command::new("bash")
            .arg(&script)
            .env("HOME", self.directory.join("home"))
            .env("PATH", path)
            .env("RESULTS", self.directory.join("results"))
            .env("NODE_PROGRAMS", programs::of_the_node())
            .env("NODE_RPC_PORT", self.rpc_port())
            .stdin(File::open(typed).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        wait_for(&mut shell);
    }

    /// What is wrong with a step, once played.
    fn fault_of(&self, number: usize, step: &Step) -> Option<String> {
        // The end of a line in HTTP.
        let printed = self.result(number, "printed").replace('\r', "");
        let printed = self.on_the_named_ports(&printed);
        let failed = self.result(number, "failed");
        let shows_an_error = step
            .output
            .as_ref()
            .is_some_and(|output| output.to_lowercase().contains("error"));
        if !failed.is_empty() && !shows_an_error {
            return Some(format!("failed: {failed}printed:\n{printed}"));
        }
        let shown = step.output.as_ref()?;
        if is_as_shown(shown, &printed) {
            return None;
        }
        Some(format!("shown:\n{shown}printed:\n{printed}"))
    }
}

/// As many ports of 127.0.0.1 as the pages name, that nobody holds.
fn free_ports() -> [String; NAMED_PORTS.len()] {
    let listeners = [(); NAMED_PORTS.len()].map(|()| TcpListener::bind("127.0.0.1:0").unwrap());
    listeners.map(|listener| listener.local_addr().unwrap().port().to_string())
}

/// Waits until the page is played. Past the time, kills everything it started.
fn wait_for(shell: &mut Child) {
    let started = Instant::now();
    while shell.try_wait().unwrap().is_none() {
        if started.elapsed() > LONGEST_PAGE {
            let group = format!("-{}", shell.id());
            Command::new("kill")
                .args(["-KILL", "--", &group])
                .status()
                .unwrap();
        }
        std::thread::sleep(PAUSE_BETWEEN_LOOKS);
    }
}

/// Plays the steps of a page, and gives its faults.
fn faults_of(name: &str, steps: &[Step]) -> Vec<String> {
    let page = PlayedPage::new(name);
    page.play(steps);
    let mut faults: Vec<String> = (1..)
        .zip(steps)
        .filter_map(|(number, step)| {
            let fault = page.fault_of(number, step)?;
            Some(format!(
                "{name}.md, line {}, {}\n{fault}",
                step.line_number, step.commands
            ))
        })
        .collect();
    if !page.directory.join("results/finished").exists() {
        faults.push(format!("{name}.md did not reach its end"));
    }
    faults
}

/// What `commands` print, played alone.
pub(crate) fn printed_by(name: &str, commands: &str) -> String {
    let steps = [step(commands, None)];
    let page = PlayedPage::new(name);
    page.play(&steps);
    assert_eq!(page.fault_of(1, &steps[0]), None);
    page.result(1, "printed")
}

/// Whether one of the `commands` makes blocks where each takes millions of tries.
fn computes_blocks(commands: &str) -> bool {
    commands.lines().any(|line| {
        let has_one_of =
            |orders: &[&str]| line.split_whitespace().any(|word| orders.contains(&word));
        let is_on_regtest = has_one_of(&[ON_REGTEST]);
        has_one_of(&LONG_WORKS) || (has_one_of(&ORDERS_THAT_MAKE_BLOCKS) && !is_on_regtest)
    })
}

/// Whether the page `name` may be played on this machine.
fn may_be_played_here(name: &str, steps: &[Step]) -> bool {
    let computes_blocks = steps.iter().any(|step| computes_blocks(&step.commands));
    let is_left_out = computes_blocks && std::env::var_os(NO_MINING_HERE).is_some();
    if is_left_out {
        println!("{name}: NOT PLAYED, it computes blocks and {NO_MINING_HERE} is set");
    }
    !is_left_out
}

#[test]
fn passing_every_command_does_what_its_page_shows() {
    let players: Vec<_> = pages()
        .into_iter()
        .map(|(name, markdown)| (name, steps_of(&markdown)))
        .filter(|(name, steps)| !steps.is_empty() && may_be_played_here(name, steps))
        .map(|(name, steps)| std::thread::spawn(move || faults_of(&name, &steps)))
        .collect();
    assert_ne!(players.len(), 0);
    let faults: Vec<String> = players
        .into_iter()
        .flat_map(|player| player.join().unwrap())
        .collect();
    assert!(faults.is_empty(), "{}", faults.join("\n\n"));
}

/// A page that is not in this list and computes blocks would do it on a rented machine: whoever writes one adds it here, and knows it.
#[test]
fn derived_the_pages_that_compute_blocks_are_these() {
    let mut computing: Vec<String> = pages()
        .into_iter()
        .filter(|(_, markdown)| {
            steps_of(markdown)
                .iter()
                .any(|step| computes_blocks(&step.commands))
        })
        .map(|(name, _)| name)
        .collect();
    computing.sort();
    assert_eq!(computing, ["settings", "your-own-chain"]);
}

#[test]
fn breaking_blocks_made_off_regtest_are_told_whatever_the_order() {
    let own_signet = "bitcoin2050-cli -datadir=\"$HOME/our-signet\"";
    for order in [
        "-generate 1 1000000000",
        "generatetoaddress 1 tb1q",
        "generatetodescriptor 1 raw(51)",
        "generateblock tb1q []",
        "-generate",
    ] {
        assert!(
            computes_blocks(&format!("cd\n{own_signet} {order}\n")),
            "{order}"
        );
        let on_regtest = format!("bitcoin2050-cli -regtest -rpcwallet=savings {order}\n");
        assert!(!computes_blocks(&on_regtest), "{order}");
    }
    for long_work in ["newchain our-town", "-regtest grind 00000020"] {
        assert!(
            computes_blocks(&format!("bitcoin2050-util {long_work}\n")),
            "{long_work}"
        );
    }
}

fn step(commands: &str, output: Option<&str>) -> Step {
    Step {
        line_number: 1,
        commands: commands.to_owned(),
        output: output.map(str::to_owned),
    }
}

#[test]
fn breaking_a_command_that_fails_is_a_fault() {
    let steps = [
        step("false\ntrue\n", None),
        step("echo one\n", Some("two\n")),
        step("bitcoin2050-cli -regtest nosuch\n", Some("5\n")),
    ];
    let faults = faults_of("breaking", &steps);
    assert_eq!(faults.len(), 3, "{faults:?}");
    assert!(faults[0].contains("failed: false"), "{}", faults[0]);
}

/// The real network, asked by mistake in a page: the node is not started.
#[test]
fn breaking_a_page_that_leaves_regtest_is_a_fault() {
    let steps = [step("bitcoin2050d\n", None)];
    let faults = faults_of("leaves-regtest", &steps);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("on regtest only"), "{}", faults[0]);
}

/// A name set by the first commands of a page is there for the next ones.
#[test]
fn neutral_the_commands_of_a_page_share_one_shell() {
    let steps = [step("kept=5\n", None), step("echo $kept\n", Some("5\n"))];
    assert_eq!(faults_of("one-shell", &steps), [""; 0]);
}
