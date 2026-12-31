<!-- title: Announce a partial Bitcoin archive to peers (BIP434), in Rust -->
<!-- description: Encode the classes of old Bitcoin blocks your node serves as the data of a BIP434 feature message in Rust, and read what a peer announces about its own. -->
# Tell your peers

The bytes go in a `feature` message (BIP434), after your `version` and before your `verack`. Send it only when both of you announced the version 70017 of the protocol, or a later one: below it, a node may refuse the message.

This makes the bytes, and reads them on the other side:

```rust
use std::collections::BTreeSet;

use bitcoin2050_partial_archives::{
    ArchiveAnnouncement, FEATURE_IDENTIFIER, STANDARD_UNIT_BLOCKS,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mine = ArchiveAnnouncement {
        unit_blocks: STANDARD_UNIT_BLOCKS.get(),
        class_count: 20,
        served_classes: BTreeSet::from([3]),
    };
    // The message holds the identifier of the feature, then these bytes.
    let data = mine.encode()?;
    println!("{} bytes under {FEATURE_IDENTIFIER:02x?}", data.len());

    // On the other side.
    let theirs = ArchiveAnnouncement::decode(&data)?;
    assert_eq!(theirs, mine);

    // Does that peer have block 800,000?
    let class = theirs.class_of_height(800_000);
    assert!(!theirs.served_classes.contains(&class));
    Ok(())
}
```

A peer may cut the chain in another way than you: 40 classes, or units of another size. `class_of_height` uses its numbers, not yours.

`FEATURE_IDENTIFIER` is the hash of a text, `FEATURE_REFERENCE`, as BIP434 asks of a feature that has no BIP of its own. From the version 70017 on, a node that does not know it ignores the message.

`to_feature_payload` makes the whole payload of the message, the identifier and the bytes each behind its length, and `from_feature_payload` reads one: `None` when it speaks of another feature.

## An announcement is not a proof

A peer says what it wants. Before you count it among the holders of a class, ask it for a block of that class, and check the block: see [Save a part about to be lost](save-a-rare-part.md).
