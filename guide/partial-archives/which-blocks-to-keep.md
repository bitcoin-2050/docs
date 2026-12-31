<!-- title: Which old Bitcoin blocks should a pruned node keep? -->
<!-- description: Cut the Bitcoin chain into units of 2,016 blocks and classes in Rust, choose the classes your node keeps, and know at once whether a height is one of them. -->
# Know which blocks to keep

The chain is cut into units of two weeks, dealt out to the classes like cards. Keep class 3 of 20:

```rust
use bitcoin2050_partial_archives::{ArchiveClasses, ArchiveUnit, UnitSize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mine = ArchiveClasses::parse("20:3")?;
    let unit_size = UnitSize::STANDARD;

    // Unit 3 holds the heights 6,048 to 8,063.
    assert_eq!(unit_size.first_height(ArchiveUnit::new(3)), Some(6_048));
    assert_eq!(unit_size.last_height(ArchiveUnit::new(3)), 8_063);
    assert!(mine.keeps_height(6_048, unit_size));
    assert!(!mine.keeps_height(8_064, unit_size));

    // The next one of this class is unit 23.
    let kept: Vec<u32> = (0..40).filter(|&unit| mine.keeps_unit(ArchiveUnit::new(unit))).collect();
    assert_eq!(kept, [3, 23]);
    Ok(())
}
```

The text is the number of classes, then those you keep: `20:3`, or `40:3,17` for two of forty. It is made to be an option of your program.

## How many classes

With 20 classes a node keeps a twentieth of the chain. All the classes grow together as the chain grows, and weigh about the same. The README of the crate has a table of sizes, computed from the real blocks.

A node with more room keeps several classes. One with `1:0` keeps everything.

## Which one

Draw it at random. If everybody took class 0, the others would be lost.

## Besides the archive

Keep the last blocks too, whatever their class: your peers ask for them, and you need them when the chain takes another way. That part is not the business of this crate.

## On a test chain

`UnitSize::of_blocks` makes smaller units, for a chain that has only a few hundred blocks.
