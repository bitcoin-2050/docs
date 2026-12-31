<!-- title: How the Bitcoin P2P protocol works: v1, v2 and its limits -->
<!-- description: The layers of bitcoin2050-p2p: messages, the plain and the encrypted (BIP324) transport, sessions and headers, with the size limits of each. -->
# How it works

## From the wire up

| Module | What it does |
| --- | --- |
| `message` | the payloads: bytes to messages, and back |
| `v1_transport`, `v2_transport` | the frames around them, in clear or encrypted |
| `transport` | either of the two, behind one type |
| `connection` | a socket that drives a transport, with timeouts |
| `session` | what two peers say to each other: hello, headers, blocks |
| `header_chain` | the headers received, each linked and checked |

Take the layer you need. Only `connection` opens a socket.

## The two transports

**v1** is the first one. Each message has a header of 24 bytes: four that name the network, the name of the message, its size, and a checksum. Anyone on the way can read it and change it.

**v2** is BIP324. The two sides exchange keys that look like random bytes, then everything is encrypted, names and sizes included. A byte that was changed on the way ends the connection. `session_id` is the same on both sides when nobody sits in the middle: compare it by another way if you need to know.

When a caller speaks v1 to a side that expected v2, that side follows.

## The limits

| What | At most |
| --- | ---: |
| The payload of a message | 4,000,000 bytes |
| Headers in a message | 2,000 |
| Hashes in a locator | 101 |
| Entries in an inventory | 50,000 |
| A user agent | 256 bytes |
| Random bytes after a v2 key | 4,095 |

They are those of nodes, or come from the largest valid block. A size is compared with its limit before any memory is reserved.

## Where it is stricter than nodes

- A message of a known kind that does not decode is an error of the connection. Nodes note it, and go on.
- A `version` must go up to its start height. Nodes also read shorter ones, which peers of that time no longer send.

## How it is checked

- **An encrypted connection with another implementation**, `bip324`: each calls the other, and reads what it sends.
- **The vectors of BIP324**, and known answers for each cipher.
- **Real sockets** on the loopback, with peers that are honest, slow, or lie.
- **Every split** of the bytes gives the same messages.
- **Nine fuzz targets**: the payloads, the lists of addresses, both transports, packets that were tampered with.
