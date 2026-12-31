<!-- title: Run a Bitcoin node over I2P or CJDNS, step by step -->
<!-- description: Let your Bitcoin node call the peers of I2P and CJDNS, and be called by them: the options, the address it keeps, and how to check which networks it reaches. -->
# Reach peers on I2P and CJDNS

These two networks give each machine an address made from a key, and encrypt what goes from one to the other. The node can look for its peers there too, beside the internet and [Tor](tor.md) or in their place. More ways to its peers make it harder to cut off.

## I2P

Install a router of I2P on the same machine, and turn its SAM bridge on: programs talk to the router by it. It listens on the port 7656. Give it a few minutes to find its own peers, then start the node:

```sh,no_run
bitcoin2050d -i2psam=127.0.0.1:7656
```

```text
I2P: persistent session 4be2d39f1c opened, at pwhnxeoxsklxgyygtx5yfpnkfrzqhzjtvlpizndlrbyp57xtqdka.b32.i2p
```

The node now has an address of its own, in `.b32.i2p`, and others can call it there without a port to open on your router. It is told to the peers of I2P, and to them alone. The node keeps it from one start to the next: its key is in `i2p_private_key`, in the [data directory](disk.md).

| You want to | Setting |
| --- | --- |
| call the peers of I2P, and be called by none | `-i2pacceptincoming=0`: the node takes another address for each peer that it calls |
| have peers of I2P only | `-onlynet=i2p`, with `-seednode=<address>.b32.i2p` at the first start |
| hide where the node is, and use both networks | the settings of [Tor](tor.md#hide-where-the-node-is), with `-onlynet=onion -onlynet=i2p` |

A call may take minutes: the router looks for the way first. An address of I2P has no port. Write it alone, or with `:0`.

## CJDNS

CJDNS gives your machine an address of IPv6 that starts with `fc`. The same range may serve a private network, so the node has to be told that yours is CJDNS:

```sh,no_run
bitcoin2050d -cjdnsreachable
```

It then calls the addresses that start with `fc`, and tells of them to others. With `-externalip=[fc…]:8333`, your own, it gives this address to the peers of CJDNS. `-onlynet=cjdns` keeps it to them. Without the option, such an address is that of a machine of your own network, and the node takes it from nobody but you.

## Check it

```sh
bitcoin2050d -regtest -i2psam=127.0.0.1:7656 -i2pacceptincoming=0 -onlynet=i2p
bitcoin2050-cli -regtest getnetworkinfo | grep -A 4 '"i2p"'
```

```json
      "name": "i2p",
      "limited": false,
      "reachable": true,
      "proxy": "127.0.0.1:7656",
      "proxy_randomize_credentials": false
```

`reachable` says that the node looks for peers there, not that the router answers. The address of the node is under `localaddresses` once the router has given it. `bitcoin2050-cli -netinfo 4` shows each peer with its network, and `getnodeaddresses 5 i2p` gives five addresses that the node knows.

## When it does not work

- `Outbound connections restricted to i2p (-onlynet=i2p) but -i2psam is not provided`: say where the bridge of the router is.
- `Cannot connect to 127.0.0.1:7656`: the router is stopped, or its bridge is off. The node tries again by itself, and waits longer each time, five minutes at most.
- `connection refused due to arbitrary port 8333`: you wrote a port after an address of I2P. Take it away.
- **No peer comes.** `-debug=i2p` tells each call and what the router answered.
