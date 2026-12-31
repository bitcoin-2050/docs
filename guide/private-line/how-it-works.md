<!-- title: How private-line works: a key exchange without signatures -->
<!-- description: The three messages that open a call of private-line, the six secrets of ML-KEM and X25519 behind its keys, the sealed messages after them, and the tests. -->
# How it works

Nobody signs during a call. Each end proves who it is because it opens a secret that only it can open: the idea is that of KEMTLS (2020) and PQNoise (2022). The keys that open these secrets last for a day, and their owner signs them once with [SHRINCS](../shrincs-rs/README.md).

## The three messages that open a call

```text
the one who calls                                     the one who answers

greeting, keys for this call              ------->
                                          <-------    a secret for these keys, new keys, keys of the day, signed
a secret for the new keys, another one
for the keys of the day, and, sealed:
who calls, and the proof                  ------->
the first word, with `call_and_say`       ------->
                                          <-------    sealed: welcome, or refused
```

"Keys" are two public keys each time, one of ML-KEM-768 (FIPS 203) and one of X25519 (RFC 7748). Every message has a length of its own that never changes:

| Message | Bytes |
| --- | ---: |
| the first one, of the caller | 1,225 |
| the answer | 9,314 |
| the second one, of the caller | 8,314 |
| together | 18,853 |

Then the one who answers says that the caller may come in, sealed, in 30 bytes more: 18,883 before the first word.

The caller looks first whether the keys of the day are signed by the one they call. Then they seal who they are, for whoever has these keys: nobody else learns it. The welcome proves that the other end has them.

## The six secrets

Three come from ML-KEM and three from X25519, one of each for:

- the keys of this call, that only the caller opens: they prove who calls;
- the new keys, that both ends forget: whoever steals the other keys later does not open this call;
- the keys of the day, that only the one who answers opens: they prove who answers.

The six are hashed with SHA-256, together with all that was said, the name of the program and the key of the one who answers. The keys of the call come out of this hash. One bit that somebody changes on the way, that of the choice of the cipher too, and nothing opens any more.

## The keys of the day

- **Of the one who answers**: one pair, signed for a day. New ones are made when half of the day has passed, in a thread of their own.
- **Of the one who calls**: 256 pairs under one signature, one for each call. So whoever listens does not see that two calls have the same caller. After 256 calls in a day, the first pair comes back.

They end after 23 to 24 hours, and the clocks of the two ends may differ by ten. Each end keeps in memory which signatures it has checked, and does not check the same bytes again at the next call.

## The sealed messages

| Part | Bytes |
| --- | --- |
| the length of what follows, in plain | 4 |
| your bytes | up to 1,048,576 |
| your word | up to 255 |
| the length of the word, the time since the call began, and the kind of the message | 10 |
| the seal | 16 |

They are sealed with AES-256-GCM when both processors have instructions for it, and with ChaCha20-Poly1305 otherwise. The one who answers chooses, and `line.cipher()` tells which one it is. Each message has a number that is used once: one that is repeated, dropped or moved does not open. The key changes after 1,024 messages, and the one before is forgotten.

A goodbye is a sealed message too, and says how many messages were heard before it. That is how `hang_up` knows that nothing is missing.

## Where things are

| Module | What it does |
| --- | --- |
| `exchange` | the three messages, with their description in front |
| `call_keys`, `day_keys` | the keys of the day of the one who calls, and of the one who answers |
| `secrets`, `seal` | the six secrets, and the two ciphers |
| `line`, `known_peer` | a call over any stream, and over TCP with its times |
| `caller`, `door`, `server` | the side that calls, the side that is called, and its places |
| `own_key`, `files`, `people_in_folder` | the key files, and those who may come in |

To read the code, start with `src/exchange.rs`: it takes ten minutes.

## How it is tested

- One bit changed at each of the 18,853 places of the exchange, each message cut, repeated or taken from another call: nobody comes in.
- The exchange written a second time from its description, for each side, and a third time in Python with nothing in common: they find the same keys and open the same messages.
- Each of the six secrets taken away in turn, thieves with every key that can be stolen, a server that passes a call on to another one.
- On Linux, the whole memory of the program is searched after a call for each of its secrets, and for the secret keys.
- A thousand strangers at the door, a system that has no file left, a program stopped at any moment while it makes its keys.
- AES-256-GCM and ChaCha20-Poly1305 against the vectors of their standards.

The commands are in the [README of the crate](https://github.com/bitcoin-2050/private-line#check-it-yourself).
