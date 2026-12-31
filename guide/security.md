<!-- title: Report a vulnerability in a Bitcoin 2050 library or this guide -->
<!-- description: Found a security fault in a Bitcoin 2050 library or in its documentation? Where to report it in private, what to give, what counts, and what happens next. -->
# Report a vulnerability

**Do not open an issue.** An issue is public, and people use this code.

Go to the repository of the library, for instance [github.com/bitcoin-2050/script](https://github.com/bitcoin-2050/script), then **Security → Report a vulnerability**. Only the maintainer sees it. If you do not know which library is at fault, take the one that you call.

## What to give

- the version or the commit;
- what somebody can do, and what they need for it;
- a program or a test that shows it, and that you ran.

## What counts

- a crash, a hang, or memory without limit, on data that comes from outside;
- a block, a transaction or a signature that other nodes refuse and the library accepts, or the other way round;
- a secret that can be read from the time, the memory or the output;
- a wrong result: a coin, an amount, a hash.

A page of this guide that leads you into something unsafe counts as well: a check left out, a wrong order. Report it on the [repository of the guide](https://github.com/bitcoin-2050/docs).

A library used against its documentation is not a vulnerability. Neither is the output of a scanner without something to run.

## What happens next

You get an answer, then a fix with a test, then a new version. The report is published once people have had time to update, with your name if you want it. Please keep it private until then.

There is no bug bounty.
