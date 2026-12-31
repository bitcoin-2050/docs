<!-- title: How a miniscript library works: types, limits and hostile scripts -->
<!-- description: How bitcoin2050-miniscript keeps an expression in memory, types it, measures its costs and chooses a witness, what a hostile script gets, and each error. -->
# How it works

## The method

An expression is a list of its parts, each one after those that it is made of. Nothing points to anything: the order alone says what belongs to what. A part takes 28 bytes, and its type is found when it is added, from the types of the parts just before it.

The type is what makes miniscript safe. It says what a part takes from the stack and leaves there, whether it can be satisfied without a signature, and whether somebody else can change what satisfies it. The rules are those of [BIP379](https://github.com/bitcoin/bips/blob/master/bip-0379.md). Where that document leaves a choice, the answer is the one of nodes.

The witness is found in one pass over the list. For each part, the library keeps the best way to satisfy it and the best way not to, and puts them together for the next one. The elements themselves are put aside once.

## How it is tested

- With a part of the vectors of BIP379, and the known expressions of nodes.
- With expressions drawn at random, whose scripts are run by a machine written for the tests: who has enough spends, nobody else does, and no spending costs more than was said.
- Against another library: the same scripts, and witnesses of the same size.
- With a fuzzing program: a script that is read is written again byte for byte.

## Safety

A script may come from a stranger. Its length is checked first, and nothing is kept beyond what a script of that length can hold. No function calls itself, so a script of 300,000 levels takes no more stack than a flat one.

The work grows with the length of what is read, except for one thing: to choose who signs in a `thresh` of a thousand parts, up to half a million witnesses are compared, and a large leaf may hold hundreds of them. `Satisfier::allows_comparisons` is asked before each step, and accepts all of them unless you write it. If you sign for strangers, count, and answer `false` when it is enough.

If a script makes the library panic, or takes longer than its length explains, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/miniscript).

## Errors

| Error | It means | Do |
| --- | --- | --- |
| `Error::Unreadable(ParseError)` | the text is no expression | `position` is the byte where it stops making sense, `reason` says why |
| `Error::Insane(Insane)` | it is one, and no money should go to it | see [what is refused](write-and-spend.md#what-is-refused) |
| `ScriptError::TooLong` | the script is larger than its context allows | it is no wallet |
| `ScriptError::NotMiniscript` | no expression has these operations | read it in another way, or leave it |
| `ScriptError::UnknownKey` | your `read_key` refused a key, or it has not the length of those of this kind of script | check the context: 33 bytes in a witness script, 32 in a leaf |
| `ScriptError::UnknownKeyHash` | the script hides a key that you do not know | ask for it: without it, you do not know who can spend |
| `KeyLengthError` | a key has not the right length, when the script is written | the same |
| `Unsatisfied::Missing` | every way to spend misses something | a signature, a secret, or time |
| `Unsatisfied::Malleable`, `NoSignature` | there is a witness, and it is not safe to send | the expression is one that `check` refuses |
| `Unsatisfied::NotWhole` | its parts do not fit together, or it is only a part | the same: ask `check` |
