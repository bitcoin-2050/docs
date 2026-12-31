<!-- title: Contribute to the Bitcoin 2050 libraries: bugs, fixes, tests -->
<!-- description: How to report a bug or send a fix to a Bitcoin 2050 library: open an issue first, answer for every line, and bring the test that fails without your change. -->
# Contribute

Bug reports and small, focused fixes are welcome. Each repository has a `CONTRIBUTING.md` that says everything. Read it first: a pull request that breaks one of its rules is closed without review. Here is the main part.

- **Open an issue first**, and wait for an answer. Only an obvious fix of a few lines can skip it.
- **One pull request, one subject.** No cleanup along the way.
- **You answer for every line**: you have read it, you know what it does, and you can explain it without help. A tool may have helped you. Your English does not need to be perfect.
- **No new dependency, and no `unsafe`.** If you think that you need one, ask in the issue.
- **No code copied from another project**, whatever its license. Name the work that you learned from.
- **Your real name**, and a sign-off on each commit: `git commit -s`.

## A bug

Say what you did, what you expected and what you got, with the version, and the smallest program that shows it. If the bug could harm somebody, [report it in private](security.md) instead.

## A fix

It comes with a test that fails without it. The name of a test starts with what it proves:

| Start of the name | What the test proves |
| --- | --- |
| `passing_` | the expected path works |
| `breaking_` | the wrong path is refused, with the exact error |
| `neutral_` | what must not change does not |
| `inverse_` | the other way round gives back the start |
| `derived_` | a consequence holds: a limit, a format, an order |

Whatever touches the rules of Bitcoin, a protocol or a file format cites its source: a BIP, a specification, or a block of the main chain that shows it.

## This guide

A sentence that is not clear is a bug too. The pages are in the [repository of the guide](https://github.com/bitcoin-2050/docs), and every example in them is run before they are published.
