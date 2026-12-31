<!-- title: Bitcoin P2P errors in Rust: what went wrong with a peer -->
<!-- description: The errors of bitcoin2050-p2p, from a closed connection to a block whose witnesses were changed: what each means, and whether to hang up on the peer. -->
# Errors

## Of a session

| `SessionError` | It means | Do |
| --- | --- | --- |
| `Connection` | the connection failed: see below | connect again, or to another peer |
| `Timeout` | nothing came in time; `expected` says what was awaited | try another peer |
| `PeerTooOld` | the peer speaks a protocol from before 2011 | try another peer |
| `HeaderChain` | a header does not fit: see below | look at which one |
| `NoHeaderProgress` | a full message of headers you already have | hang up: the peer goes in circles |
| `BlockNotFound` | the peer does not have this block | ask another one |
| `UnexpectedBlock`, `MerkleRootMismatch`, `MissingCoinbase` | the block is not the one of the header | hang up |
| `WitnessCommitmentMismatch`, `WitnessReservedValueInvalid`, `UnexpectedWitness` | the witnesses were changed | hang up, and ask another peer for the block |
| `BlockNotInChain` | you asked for a block that is not in the chain you gave | correct your program |
| `Addresses` | the list of addresses that the peer gave makes no sense | hang up |
| `OwnMessage`, `RandomSourceFailed` | the fault is on your side | see the message |

A block that does not match says something of the peer, and nothing of the block: the same hash, asked elsewhere, can be good.

## Of the headers

| `HeaderChainError` | It means | Do |
| --- | --- | --- |
| `DoesNotExtendTip` | the header follows a block that is not the last one | `sync_headers` follows a reorganisation by itself. If you call `append` yourself: `branch_for` gives the chain where the other branch starts, `work_above` says which one to keep |
| `InvalidProofOfWork` | nobody did the work it claims | hang up |
| `TimeTooOld` | it is not later than the median of the eleven before it | hang up |
| `HeaderBudgetExceeded` | the chain is full | on mainnet, with the budget by default, a peer that lies; else raise the budget |
| `HeightOverflow`, `Locator` | cannot happen with a real chain | report it |

The headers before the one at fault stay in the chain.

## Of a connection

| `ConnectionError` | It means | Do |
| --- | --- | --- |
| `PeerClosed` | the other side left | connect again later |
| `Socket` | the system refused: `operation` and `kind` say what | see the kind; `is_read_timeout` tells a mere wait |
| `DeadlinePassed` | the time you gave is over | try another peer |
| `Transport` | the bytes are not the protocol | hang up |
| `Message` | a message of a known kind does not decode | hang up, or go on if you want to be as patient as nodes |
| `Secrets` | the keys of the connection could not be made | the random generator of the system failed |

## Of the bytes

`TransportError` ends a connection. The usual ones:

- `WrongNetworkMagic`, `V1PeerOnAnotherNetwork`: the peer is on another network, or is no Bitcoin node;
- `PayloadTooLarge`, `PacketTooLarge`: a size that no valid message has;
- `PacketAuthenticationFailed`: a byte was changed, or the other side does not have the right keys;
- `MissingGarbageTerminator`: the peer does not speak v2.

A `DroppedMessage` ends nothing: a wrong checksum, a name that is no name, a kind of message unknown here. Nodes forget them too. `dropped_messages` counts them.
