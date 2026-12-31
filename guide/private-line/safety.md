<!-- title: Who can read or fake an encrypted call: keys, thieves, listeners -->
<!-- description: What somebody gets who listens to a call of private-line, stands in the middle, or steals a key: what stays closed, what still shows, and what to do about it. -->
# Keys, thieves and listeners

## Who gets what

| Somebody | What they get |
| --- | --- |
| listens, or records everything | nothing of what is said, nor who calls. [They still see this](#seen-by-whoever-listens) |
| stands in the middle, changes, repeats or cuts | the call ends, and both ends know that it was cut |
| breaks X25519 with a quantum computer, one day | the same: ML-KEM still stands in front of them |
| breaks ML-KEM, one day | the same: X25519 still stands in front of them |
| breaks both, one day | what was said in the calls that they recorded, and the place of either end |
| steals the keys of the day of one end, or of both | their place until these keys end by the clock of the other end: a day, and as much more as this clock is late. No call that was recorded opens. With those of a caller, they find which calls of that day were theirs |
| steals the secret key of one end | the place of that end, until you replace the key. Not the place of others in front of it |
| shows the public key of somebody else, or the signed keys of their day | nothing, not even whether that person is in the list |
| plays a whole call again | nothing |
| takes the keys of a call from the memory | the rest of this call, and the last 1,024 messages of each end at most |

[Quantum computers](quantum-computers.md) says more of the lines about X25519 and ML-KEM.

**You think that a key was stolen?** Remove its public file at the other ends now, then [make another one](keys.md#a-key-that-is-lost-or-stolen). `CallError::NoPlaceFor`, for a person who should have one call open, can be a sign: somebody else may call in their place.

## Seen by whoever listens

- That this is a call of this protocol, between which two addresses, when, how many bytes each message has, and whether each processor has instructions for AES.
- That a line is slow, or that a lot is said on it at once: it leaves in two pieces then, and the end that hears answers with short messages. So they see whether the program at that end hears or is at work, and how long the one who speaks is patient.
- Whether the caller was refused: the line ends there.
- That two addresses are the same server: it shows the same keys to everybody all day, and to a stranger who asks. When these keys end, too: they were signed 23 to 24 hours before.
- For whoever has the public key of the server, that this is the one. They can also check a name of a program that they think of: put nothing private in it.
- When a program calls more than 256 times in a day, or is started many times, that some of these calls have the same caller, not which one.

If the size of a message says something by itself, make all of them as long: fill the short ones.

## Strangers at the door

Anybody can open a connection to a server. Until they have proved who they are, they get one of the 64 places for strangers, and lose it when somebody else needs it. No more bytes are read of them than the exchange has. [Choose who may call](who-may-call.md#how-many-at-once) has the numbers, and how to change them.

Somebody of your list is no stranger: they may have 64 calls open. Give fewer with `most_calls_of_one` when one key should have one call.

What comes from the other end was sealed by them, and is not true for that. Read a message as you read any data from outside: check its length, and what it asks for.

## In memory

- The keys of a call are wiped when they have served, and so is the stack under them.
- The secret key is read from its file to sign, and wiped right after. With `OwnKey::in_memory`, it stays in the memory of your program.
- Keys that the system wrote to its swap file, or in an image of the memory, are out of reach of the crate.
- What you say and what you hear is yours: the crate does not wipe the bytes that it gives you.

## On the disk

[Make the keys and keep them](keys.md#the-folder-of-a-secret-key) says who can read the files, and which ones to keep out of your copies.

## Report a fault

Somebody who comes in without a key of the list, who reads or changes what is said, a secret that can be read from the time, the memory or the files, a stranger who shuts the door to the others: do not open an issue. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/private-line).
