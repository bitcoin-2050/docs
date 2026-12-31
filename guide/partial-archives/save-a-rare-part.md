<!-- title: Keep rare Bitcoin blocks alive: choosing an extra archive class -->
<!-- description: Count which peers really serve each part of the Bitcoin history and decide in Rust when your node should keep one more, without being pushed around. -->
# Save a part about to be lost

Ask your peers for a block of each class, and count those that really send it. When a class has fewer than three holders, take it too, if your disk has room for as much again:

```rust
use std::collections::BTreeSet;

use bitcoin2050_partial_archives::{
    ChoiceRules, ClassHolders, ExtraDecision, Situation, decide_extra_class,
};

fn main() {
    let situation = Situation {
        // Class 2 has one holder left. `ClassHolders::counted` counts from what each peer sent.
        holders: &ClassHolders::new(vec![6, 4, 1, 5]),
        own_classes: &BTreeSet::from([3]),
        // The classes that nobody could give you, if any: the next rarest is then saved while there is time.
        not_found: &BTreeSet::new(),
        extra: None,
        has_room_for_extra: true,
        now_unix_seconds: 1_800_000_000,
        // Drawn at random once, and written down with your class.
        drawn: 0x5eed,
    };
    let decision = decide_extra_class(&situation, &ChoiceRules::default());
    assert_eq!(decision, ExtraDecision::Adopt { class: 2 });
}
```

Ask again once a week, with the extra class you keep now in `extra`. The answer is `Keep`, `Adopt` or `Switch`.

## Why it is slow to change its mind

Anyone can come, claim to hold a class, and leave. If you followed every move, a stranger could make you download old blocks for ever. So:

- a class is kept for 30 days at least;
- you leave it for another one only when the other is at risk, and has at least three holders fewer.

Those who hold a class all see about the same count. If each left it as soon as it was well kept, all would leave on the same day and the class would be lost. So each has its turn: every month, one in twice as many as they are may leave, and `drawn` says which. Asking more often changes nothing.

`ChoiceRules` holds these numbers. The defaults are `AT_RISK_HOLDERS`, `SWITCH_GAP_HOLDERS` and `MINIMUM_HOLD_DAYS`.

## Counting well

- Count over weeks, not over the ten peers of the moment. With 40 classes and one kept by each node, ten peers leave nearly every class with fewer than three holders; four hundred leave almost none.
- An ordinary node, which has the whole chain, holds every class: with three of them, nothing is at risk.
- Count only those who sent you a block of the class, and whose block was the right one.
- Count one for each operator if you can tell: ten addresses of the same machine are one holder.
- Forget old answers: a node that served a block last year may be gone.
