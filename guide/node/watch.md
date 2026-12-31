<!-- title: Watch a Bitcoin node with Prometheus and Grafana -->
<!-- description: Let your Bitcoin node give its height, its peers, its memory and its disk to Prometheus and Grafana, without a password to leak and without telling who you are. -->
# Watch the node

One node is easy to look after: you ask it from time to time. For ten, or to be woken when one stops, let a program ask for you. The node gives its measures as text, which Prometheus reads and Grafana draws.

```sh
bitcoin2050d -regtest -metricsbind=127.0.0.1:9332
curl -s http://127.0.0.1:9332/metrics | grep bitcoin2050_peers
```

```text
# HELP bitcoin2050_peers The peers connected.
# TYPE bitcoin2050_peers gauge
bitcoin2050_peers{direction="inbound"} 0
bitcoin2050_peers{direction="outbound"} 0
```

Each value has its line, under what it means. Without `grep`, you see them all, and these among them:

| Measure | What it says |
| --- | --- |
| `bitcoin2050_blocks`, `bitcoin2050_headers` | the last block connected, and the best one known: when they differ for long, the node is late |
| `bitcoin2050_tip_time_seconds` | the time written in the last block |
| `bitcoin2050_verification_progress_ratio` | how far the first synchronization is, from 0 to 1 |
| `bitcoin2050_initial_block_download` | 1 until the node has caught up with the network |
| `bitcoin2050_history_blocks`, `bitcoin2050_history_target_blocks` | the old blocks checked under a snapshot, and how many there are: equal once it is done, and absent from a node that starts again after that |
| `bitcoin2050_peers` | the peers, by who called whom |
| `bitcoin2050_received_bytes_total`, `bitcoin2050_sent_bytes_total` | the bytes exchanged with them since the start |
| `bitcoin2050_mempool_transactions`, `bitcoin2050_mempool_vbytes` | the transactions waiting for a block |
| `bitcoin2050_mempool_minimum_fee_sats_per_kvb` | what a transaction must pay to wait there |
| `bitcoin2050_disk_bytes` | the files, blocks and coins apart |
| `bitcoin2050_memory_held_bytes` | the memory, by what it is used for |
| `bitcoin2050_validation_wait_seconds_total` | how long the checks of the blocks stood still, by what they waited for: `blocks` is the network, `coins_to_take_in` a disk that is behind |
| `bitcoin2050_uptime_seconds`, `bitcoin2050_build_info` | how long it has run, its version and its network |

## Tell Prometheus

```text
scrape_configs:
  - job_name: bitcoin
    scrape_interval: 15s
    static_configs:
      - targets: ["127.0.0.1:9332"]
```

Two rules are worth an alarm: the node no longer answers, and `bitcoin2050_headers - bitcoin2050_blocks` stays above 3 for ten minutes.

## What to know

- **There is no password.** So the node only takes an address of this machine, or of a private network. To watch a node from another machine, join them with a private network such as WireGuard, and give its address there.
- **The answer names nobody.** It holds numbers, the version and the network: no address of a peer, no wallet, no path. All the same, a public page should choose what it shows: a chart tells when you restart, and how you are connected.
- **Nothing is given unless you ask.** Without `-metricsbind`, the node does not listen for this at all.
