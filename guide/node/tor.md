<!-- title: Run a Bitcoin node over Tor: onion service, proxy and onlynet -->
<!-- description: Let your Bitcoin node use Tor: its own onion service, every connection through the proxy, onion peers only, and how to check that nothing goes around it. -->
# Go through Tor

The peers of your node see the address it calls from. Tor carries a connection through several machines, so that the one you call does not know where you are. It also gives your node an address of its own, in `.onion`: others can call it without a port to open on your router.

## With Tor on the same machine

Install Tor, and put these two lines in its `torrc`:

```text
ControlPort 9051
CookieAuthentication 1
```

Start Tor, then the node, with nothing more:

```sh,no_run
bitcoin2050d
```

```text
Got tor service ID pg6mmjiyjmcrsslvykfwnntlaru7p5svn6y2ymmju6nubxndf4pscryd.onion, advertising service pg6mmjiyjmcrsslvykfwnntlaru7p5svn6y2ymmju6nubxndf4pscryd.onion:8333
```

The node now has its onion service, and calls those of the others beside its usual peers. The service keeps its address from one start to the next: its key is in `onion_v3_private_key`, in the [data directory](disk.md). When Tor stops, the node looks for it again, and takes the same address back.

Your usual peers still see where you are. To hide it, read on.

## Hide where the node is

```sh,no_run
bitcoin2050d -proxy=127.0.0.1:9050 -onlynet=onion -bind=127.0.0.1=onion -seednode=<address>.onion
```

| Option | What it does |
| --- | --- |
| `-proxy=127.0.0.1:9050` | sends every connection to the internet through Tor, the search for the first peers too. The node no longer listens to the internet |
| `-onlynet=onion` | picks onion peers only |
| `-bind=127.0.0.1=onion` | lets others call you, by your onion service and nothing else. Leave it out to be called by nobody |
| `-seednode` | the first node to ask for addresses. Needed once: the node remembers those it learns |

If Tor stops, the node waits for it. It never goes around.

For the first address, ask a node of yours that is not hidden: [`getnodeaddresses`](#the-addresses-the-node-knows) gives some. To keep these settings, write them in [`bitcoin.conf`](settings.md), without the dash.

## Send a payment without showing that it comes from you

The first node that tells of a payment is often that of the one who pays. With `-privatebroadcast=1`, a payment given to `sendrawtransaction` leaves through Tor or I2P only: three peers drawn at random get it, each over a connection of its own that says nothing else and closes at once.

```sh,no_run
bitcoin2050d -privatebroadcast=1 -walletbroadcast=0
```

The payments of the wallets do not take this way by themselves. With `-walletbroadcast=0`, the wallet makes and signs the payment and sends it to nobody. You then give it to `sendrawtransaction`:

```sh,no_run
txid=$(bitcoin2050-cli sendtoaddress <address> 0.01)
bitcoin2050-cli sendrawtransaction "$(bitcoin2050-cli gettransaction "$txid" | sed -n 's/^ *"hex": "\(.*\)".*/\1/p')"
bitcoin2050-cli getprivatebroadcastinfo
```

`getprivatebroadcastinfo` lists the payments on their way, the peers that were given each one, and when they took it. The payment is not in your mempool yet: it enters when another node tells yours of it, and leaves the list then. As long as it does not come back, one more peer gets it. `abortprivatebroadcast <txid>` stops that, but does not take the payment back from the peers that have it.

- **Tor or [I2P](i2p-cjdns.md#i2p) must be there.** Without a way to one of them, the node does not start. If it stops later, the payment waits. Through I2P, each peer is called from a new address, never from that of the node.
- **It does not go with `-connect`**, which lets the node pick no peer. Use `-maxconnections=0` with `-addnode` instead.
- **Keep `-proxyrandomize`**, or these connections may share a circuit with the others.

## Check it

```sh
bitcoin2050d -regtest -proxy=127.0.0.1:9050 -onlynet=onion
bitcoin2050-cli -regtest getnetworkinfo | grep -A 4 '"onion"'
```

```json
      "name": "onion",
      "limited": false,
      "reachable": true,
      "proxy": "127.0.0.1:9050",
      "proxy_randomize_credentials": true
```

For `ipv4` and `ipv6`, `reachable` is `false`. Your own address is under `localaddresses`, and `bitcoin2050-cli -netinfo 4` shows each peer with its network.

The connections of the program tell the rest. On a hidden node, they all lead to `127.0.0.1`:

```sh,no_run
lsof -nP -a -iTCP -iUDP -p "$(pgrep -x bitcoin2050d)"
```

## What you name yourself

- **An internet address that you give is called too.** `-onlynet` is about the peers that the node picks: with `-onlynet=onion` alone, `-connect` or `-addnode` with an internet address goes straight there. Add `-proxy`, and it goes through Tor.
- **An address of your own network is called directly**, even with `-proxy`: Tor cannot lead to `192.168.1.5`, and the connection never leaves your home. This is for the addresses that you give, with `-connect`, `-addnode` or `-seednode`. When a peer tells of such an address, the node calls it in no case.
- **A name is looked up by Tor.** With `-proxy`, `-connect=node.example.com` is given to it as it is: no name server of your network learns whom you call. Without a proxy, the system looks it up.
- **Give the proxy by its number.** With a name, as in `-proxy=localhost:9050`, the node asks the system for it at the start. With `-torcontrol`, it asks each time it looks for Tor.

## The addresses the node knows

`getnodeaddresses` gives nodes that yours has heard of, drawn at random: how many, then on which network. `0` gives them all.

```sh,no_run
bitcoin2050-cli getnodeaddresses 1 onion
```

```json
[
  {
    "time": 1798240924,
    "services": 3081,
    "address": "pg6mmjiyjmcrsslvykfwnntlaru7p5svn6y2ymmju6nubxndf4pscryd.onion",
    "port": 8333,
    "network": "onion"
  }
]
```

`time` is when the node was last seen, as far as yours was told. Nobody promises that it still answers. `getaddrmaninfo` counts them by network.

A node that is alone knows nobody:

```sh
bitcoin2050-cli -regtest getnodeaddresses 0
```

```json
[
]
```

## Other cases

| You want to | Setting |
| --- | --- |
| call onion services through another proxy than the rest | `-onion=127.0.0.1:9150` |
| reach the proxy by a file, when it is on the same machine, but not on Windows | `-proxy=unix:/run/tor/socks` |
| find a control port that is elsewhere | `-torcontrol=127.0.0.1:9151` |
| give the control port its password | `-torpassword`, when Tor has `HashedControlPassword` |
| have nothing to do with Tor | `-listenonion=0` |
| keep `-proxy`, without the onion services | `-onion=0` |

Each connection has a circuit of its own in Tor: two of your peers cannot tell by it that they talk to the same node. `-proxyrandomize=0` takes that away.

## When it does not work

- `no control port at …`: Tor is stopped, or its `torrc` lacks `ControlPort 9051`. Without Tor, this line is all you see of it.
- `the authentication cookie … cannot be read`: the node runs as a user who may not read Tor's cookie. On Debian and Ubuntu, `sudo usermod -aG debian-tor "$USER"`, then log in again.
- `this Tor asks for a password`: give it with `-torpassword`.
- `… asks for no proof, and is given the private key of the onion service`: another program that would answer there in the place of Tor would get the key, and could pass for this node. Put `CookieAuthentication 1` in the `torrc`: the node then gives nothing before Tor has proved that it knows the cookie. Or start the node with `-listenonion=0`.
- **No onion peer comes.** Onion services come and go: many tries fail, and a connection takes a few seconds. `-debug=tor` and `-debug=net` tell each one.
