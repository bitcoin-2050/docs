<!-- title: Run a Bitcoin node with Docker, Compose or Kubernetes -->
<!-- description: Run the Bitcoin 2050 node from its official image: one command with Docker, one file for Compose or Kubernetes, your data kept, on a Raspberry Pi too. -->
# Docker and Kubernetes

The image holds the programs of the release, to the byte, and what they need to run: nothing to build, nothing to install beside. It is made for 64-bit computers, `amd64` and `arm64`, and is 38 MB to download. Docker Hub has the same one, under the name `bitcoin2050/bitcoin-node`.

```sh,no_run
docker run --detach --name my-node --restart unless-stopped \
  --publish 8333:8333 --volume bitcoin2050:/home/bitcoin2050/.bitcoin-2050 \
  --stop-timeout 600 ghcr.io/bitcoin-2050/bitcoin-node
```

The node runs, and starts to download the chain: read [The first start](first-start.md) for the time and the disk that it takes. Ask it where it is, or anything else, inside its container:

```sh,no_run
docker exec my-node bitcoin2050-cli -getinfo
docker exec my-node bitcoin2050-cli help
docker logs --tail 20 my-node
```

In its first seconds, it may answer `error code: -28`: it is not ready yet. Ask again.

| In the first command | Why |
| --- | --- |
| `--publish 8333:8333` | other nodes can call yours. Without it, yours still calls them, and follows the chain as well |
| `--volume bitcoin2050:...` | the blocks, the coins and your wallets are in the volume `bitcoin2050`. They stay when the container goes |
| `--stop-timeout 600` | the node writes what it holds before it leaves. Docker gives ten seconds to a program unless you say more, then ends it as a power cut does |

Stop it with `docker stop my-node`, and start it again with `docker start my-node`: it goes on from there. Stopped with its own command `stop`, it comes back at once, since Docker was asked to keep it running.

## Try it first on a network of your own

Nobody else is there, coins are worth nothing, and there is nothing to download. The settings are in a file, which the node and its commands both read. The node is another user than you, so the file must be open to all:

```sh,no_run
echo "regtest=1" > practice.conf
chmod a+r practice.conf
docker run --detach --name practice \
  --volume "$PWD/practice.conf:/home/bitcoin2050/.bitcoin-2050/bitcoin.conf:ro" ghcr.io/bitcoin-2050/bitcoin-node
sleep 3
docker exec practice bitcoin2050-cli createwallet savings
docker exec practice bitcoin2050-cli -generate 101
docker exec practice bitcoin2050-cli getbalance
docker rm --force --volumes practice
```

The balance is `50.00000000`. The last command throws it all away.

## Change a setting

Options go after the name of the image, as they would after `bitcoin2050d`. To keep them, write them in [`bitcoin.conf`](settings.md), put it in the volume, and start the node again:

```sh,no_run
echo "maxconnections=40" >> bitcoin.conf
docker run --rm --interactive --network none --user 65532:65532 --volumes-from my-node \
  --workdir /home/bitcoin2050/.bitcoin-2050 busybox:1.38.0 \
  sh -c 'umask 077; cat > bitcoin.conf' < bitcoin.conf
docker restart my-node
```

The image of the node has no program to write a file. So a small container, `busybox`, writes this one in the volume of `my-node`, and is gone. It works as the user of the node, 65532, so the node can read the file, and it has no network. `docker cp` would leave the file to your own user, and the node may then have no right to read it.

**Keep this file, and add to it.** The new one takes the place of the one before, so a file with one line would leave out all your other settings. No longer have it? Take it back first: `docker cp my-node:/home/bitcoin2050/.bitcoin-2050/bitcoin.conf .`

Three things are particular to a container:

- **Memory.** The node sees the memory of the computer, not the limit that you give to the container. With `--memory`, say also how much it may keep for the coins: `dbcache=450`, in MiB. It uses more than this in all.
- **Commands of yours.** The image has no shell, so that whoever would get in finds no tool. `-blocknotify` and [the others like it](settings.md#run-a-command-of-yours) need one: [listen to ZeroMQ](news.md) instead.
- **Test networks.** Write `testnet4=1` or `signet=1` in the file rather than on the command line: `bitcoin2050-cli` then finds the node by itself, and so does the check below. Other nodes call it on port 48333 or 38333. It keeps every block there, unless you write `prune=550` too.

## Is it well?

`docker ps` says `healthy` as soon as the node answers, however far it is in the chain: a node that downloads is well. It says `starting` while the node reads its files, for an hour at most, and `unhealthy` when it no longer answers.

## Call it from your programs

The commands are answered inside the container alone. Whoever can call them can spend the coins of the wallets, and the password goes in clear: open them to this computer only, never to the internet.

Choose a password. The node gets a hash of it, as in [JSON-RPC](rpc.md#a-user-of-its-own). These lines are added to [your file of settings](#change-a-setting):

```sh,no_run
password=$(openssl rand -hex 32)
salt=$(openssl rand -hex 16)
hash=$(printf '%s' "$password" | openssl dgst -sha256 -hmac "$salt" | sed 's/.* //')
cat >> bitcoin.conf <<'end'
rpcbind=0.0.0.0
rpcallowip=172.16.0.0/12
rpcallowip=192.168.0.0/16
end
echo "rpcauth=shop:$salt\$$hash" >> bitcoin.conf
docker run --rm --interactive --network none --user 65532:65532 --volumes-from my-node \
  --workdir /home/bitcoin2050/.bitcoin-2050 busybox:1.38.0 \
  sh -c 'umask 077; cat > bitcoin.conf' < bitcoin.conf
```

The two networks are those that Docker gives to its containers. On a test network, these lines go [under its name](settings.md#how-to-write-it), `[testnet4]` or `[signet]`, and the port is 48332 or 38332 rather than 8332.

Then publish the port, for `127.0.0.1` alone. The ports of a container are set when it is made, so make it again: the volume stays.

```sh,no_run
docker stop my-node
docker rm my-node
docker run --detach --name my-node --restart unless-stopped \
  --publish 8333:8333 --publish 127.0.0.1:8332:8332 \
  --volume bitcoin2050:/home/bitcoin2050/.bitcoin-2050 \
  --stop-timeout 600 ghcr.io/bitcoin-2050/bitcoin-node
sleep 3
curl --silent --user "shop:$password" http://127.0.0.1:8332 \
  --data '{"jsonrpc": "2.0", "id": 1, "method": "getblockcount"}'
```

Keep `127.0.0.1:` in front of the port. Without it, Docker opens the port to your whole network, past most firewalls. From now on, this command is yours: use it again each time that you make the container again.

## Save your wallets

The chain can be downloaded again. Your wallets cannot. Make one that the node opens each time it starts:

```sh,no_run
docker exec my-node bitcoin2050-cli -named createwallet wallet_name=savings load_on_startup=true
```

Without `load_on_startup`, a wallet is closed when the node starts again, and `getbalance` answers `No wallet is loaded`. **Your coins are still there.** Open it, now and at each start. If it is open already, close it first, with `unloadwallet savings`:

```sh,no_run
docker exec my-node bitcoin2050-cli loadwallet savings true
```

Do not leave it closed for long: once the node has deleted blocks that the wallet has not read, two days by default, [it refuses to open it](wallet-safety.md#restore-it).

Make a copy, and take it out of the volume:

```sh,no_run
docker exec my-node bitcoin2050-cli backupwallet /home/bitcoin2050/.bitcoin-2050/savings.copy && \
  docker cp my-node:/home/bitcoin2050/.bitcoin-2050/savings.copy savings.copy
```

If the first command answers `No wallet is loaded`, nothing was copied: open the wallet, as above, and do it again. The second command takes the place of the `savings.copy` of this folder: give another name to the one that you have, and keep it until the new one is there.

Whoever has this file can spend your coins, unless the wallet has a password. To put it back, in this node or in a new one, write it in the volume first:

```sh,no_run
docker run --rm --interactive --network none --user 65532:65532 --volumes-from my-node \
  --workdir /home/bitcoin2050/.bitcoin-2050 busybox:1.38.0 \
  sh -c 'umask 077; cat > savings.copy; sha256sum savings.copy' < savings.copy
openssl dgst -sha256 savings.copy
```

The two sums must be the same: the whole copy is there. Then make a wallet from it:

```sh,no_run
docker exec my-node bitcoin2050-cli restorewallet savings /home/bitcoin2050/.bitcoin-2050/savings.copy true
```

`true` opens the wallet at each start. A wallet that has this name already is never replaced: to try your copy beside it, give another name. With two wallets open, say which one you speak to: `bitcoin2050-cli -rpcwallet=savings getbalance`.

**Make a new copy often.** The node looks in its blocks for the payments that came since the copy, and by default it is only sure to keep those of the last two days. It refuses an older copy: `Prune: last wallet synchronisation goes beyond pruned data`. Your coins are not lost. Start a new node, with another name and on a new volume, once the first is stopped, and put the copy in it at once, before it has downloaded the chain: it reads each block for your wallet before it deletes it.

[Keep your wallet safe](wallet-safety.md) says the rest. `docker volume rm bitcoin2050` deletes them with everything else.

## Take a new version

Take it, then make the container again **with your own command**, the one that you gave last. This is the first of this page: if you have opened the port of the commands, or given options, yours says more.

```sh,no_run
docker pull ghcr.io/bitcoin-2050/bitcoin-node
docker stop my-node
docker rm my-node
docker run --detach --name my-node --restart unless-stopped \
  --publish 8333:8333 --volume bitcoin2050:/home/bitcoin2050/.bitcoin-2050 \
  --stop-timeout 600 ghcr.io/bitcoin-2050/bitcoin-node
```

Without a version, you get the last one. `ghcr.io/bitcoin-2050/bitcoin-node:1.0.0` is always this one. GitHub signs where each image comes from, and its command-line tool checks it:

```sh,no_run
gh attestation verify oci://ghcr.io/bitcoin-2050/bitcoin-node:1.0.0 --repo bitcoin-2050/node
```

## With Compose

One file says it all, with stricter rules than the command above: the node can write in its volume and nowhere else, and has no right over the system.

```sh,no_run
curl --remote-name https://raw.githubusercontent.com/bitcoin-2050/node/main/container/compose.yaml
docker compose up --detach
docker compose exec node bitcoin2050-cli -getinfo
```

**Coming from the first command of this page?** Stop that container first, with `docker stop my-node` and `docker rm my-node`. This file names the same volume, `bitcoin2050`: the node goes on from there, with your wallets and your settings. Compose warns that it did not make this volume: that is so, and it uses it. If your data are in a folder, write its path in the file, in the place of `data` before `:/home/bitcoin2050`.

Options go in `command`, in this file, or in `bitcoin.conf`, in the volume. Add to [the file that you have](#change-a-setting), since this one too takes the place of the other:

```sh,no_run
echo "maxconnections=40" >> bitcoin.conf
docker run --rm --interactive --network none --user 65532:65532 --volumes-from bitcoin2050-node-1 \
  --workdir /home/bitcoin2050/.bitcoin-2050 busybox:1.38.0 \
  sh -c 'umask 077; cat > bitcoin.conf' < bitcoin.conf
docker compose restart
```

`bitcoin2050-node-1` is the name that Compose gives to the container. To [save your wallets](#save-your-wallets) or put them back, write it in the place of `my-node`.

For a new version, change the one that `image` names, then `docker compose up --detach` again. `docker compose down` stops the node and keeps its data. With `--volumes`, it also deletes the volume that Compose made, your wallets included. A volume that `docker run` made stays, until `docker volume rm bitcoin2050`.

## With Kubernetes

The files are in the repository of the node: a StatefulSet of one pod, its volume of 30 GiB, its settings, and the checks that start it again if it stops answering.

```sh,no_run
git clone https://github.com/bitcoin-2050/node
cd node
kubectl apply --kustomize container/kubernetes/node
kubectl --namespace bitcoin2050 rollout status statefulset/bitcoin2050
kubectl --namespace bitcoin2050 exec bitcoin2050-0 -- bitcoin2050-cli -getinfo
```

The settings are in `container/kubernetes/node/bitcoin.conf`. Change them and apply again: the node stops, writes what it holds, and starts with the new ones. For a new version, change `newTag` in `kustomization.yaml`, and apply again too.

The pod asks for 2 GiB of memory and may use 6. The cluster must give a volume by itself to who asks for one; most do. The commands are answered inside the pod alone.

To let programs of the cluster call the node, give it a user, made [as above](#call-it-from-your-programs), then apply the other directory in the place of the first:

```sh,no_run
kubectl --namespace bitcoin2050 create secret generic bitcoin2050-rpc --from-literal=rpcauth="shop:$salt\$$hash"
kubectl apply --kustomize container/kubernetes/rpc
kubectl --namespace bitcoin2050 rollout status statefulset/bitcoin2050
```

They find it at `http://bitcoin2050-rpc.bitcoin2050.svc:8332`. Only the pods with the label `bitcoin2050-rpc: allowed` get there, if the network of your cluster applies such rules.

To stop the node and keep everything, ask for no pod. For one, it comes back:

```sh,no_run
kubectl --namespace bitcoin2050 scale statefulset/bitcoin2050 --replicas=0
kubectl --namespace bitcoin2050 scale statefulset/bitcoin2050 --replicas=1
```

**`kubectl delete --kustomize` deletes the volume too, and the wallets in it.** So take a copy of them out of the cluster. Make the wallet so that each new pod opens it, and ask for its copy:

```sh,no_run
kubectl --namespace bitcoin2050 exec bitcoin2050-0 -- bitcoin2050-cli -named createwallet wallet_name=savings load_on_startup=true
kubectl --namespace bitcoin2050 exec bitcoin2050-0 -- bitcoin2050-cli backupwallet /home/bitcoin2050/.bitcoin-2050/savings.copy
```

The image of the node has no program that gives a file, so `kubectl cp` does not work with it. A small pod beside it sees the same volume, for an hour at most. Once it has ended, `apply` does not start it again: remove it first, with the last command of this part.

```sh,no_run
kubectl apply --filename container/kubernetes/wallet-copy.yaml
kubectl --namespace bitcoin2050 wait --for=condition=Ready pod/wallet-copy --timeout=120s
(umask 077; kubectl --namespace bitcoin2050 exec wallet-copy -- cat /data/savings.copy > savings.copy)
kubectl --namespace bitcoin2050 exec wallet-copy -- sha256sum /data/savings.copy
openssl dgst -sha256 savings.copy
```

The two sums must be the same. The file goes from the cluster to your disk, for you alone, and nothing of it is shown. To put it back, in this cluster or in another, with the same small pod, and the same sum once it is there:

```sh,no_run
kubectl cp savings.copy bitcoin2050/wallet-copy:/data/savings.copy
kubectl --namespace bitcoin2050 exec wallet-copy -- sha256sum /data/savings.copy
kubectl --namespace bitcoin2050 exec bitcoin2050-0 -- bitcoin2050-cli restorewallet savings /home/bitcoin2050/.bitcoin-2050/savings.copy true
```

Then remove it: whoever can enter this pod can read your wallets.

```sh,no_run
kubectl --namespace bitcoin2050 delete pod wallet-copy
```

## On a Raspberry Pi, or another small computer

- **A 64-bit system.** `uname --machine` answers `aarch64`. With a 32-bit one, Docker finds no image.
- **A disk, not a memory card.** Keep 25 GB free. The whole chain is written once, and deleted as it goes: give this work to an SSD. Make a folder on it for the user of the container, 65532, and name it in the place of the volume: `--volume /mnt/ssd/bitcoin2050:/home/bitcoin2050/.bitcoin-2050`.
- **Less memory.** Under 4 GB, the node takes a smaller cache by itself. `-blocksonly` and `-maxconnections=20` leave more to the rest: see [Settings](settings.md#blocks-alone).
- **More time.** The processor of this computer checks the whole chain. From a snapshot, the node is ready sooner: see below.

```sh,no_run
sudo mkdir -p /mnt/ssd/bitcoin2050
sudo chown 65532:65532 /mnt/ssd/bitcoin2050
```

To start from [a snapshot](first-start.md#start-from-a-snapshot), put its file in that folder before the first start, and give the node its path in the container:

```sh,no_run
sudo mv utxo-965000.dat /mnt/ssd/bitcoin2050/
sudo chown 65532:65532 /mnt/ssd/bitcoin2050/utxo-965000.dat
docker run --detach --name my-node --restart unless-stopped \
  --publish 8333:8333 --volume /mnt/ssd/bitcoin2050:/home/bitcoin2050/.bitcoin-2050 \
  --stop-timeout 600 ghcr.io/bitcoin-2050/bitcoin-node \
  -snapshot=/home/bitcoin2050/.bitcoin-2050/utxo-965000.dat
```

The option counts the first time only. Once `docker exec my-node bitcoin2050-cli -getinfo` gives a block after that of the snapshot, the file is of no use any more: `sudo rm /mnt/ssd/bitcoin2050/utxo-965000.dat`.
