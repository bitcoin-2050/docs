<!-- title: Errors of an encrypted call in Rust: what to do for each -->
<!-- description: Each CallError and KeyFileProblem of bitcoin2050-private-line: what happened, whether your last words may have been heard, and what to do about it. -->
# Errors

```rust
use bitcoin2050_private_line::CallError;

/// What the till shows to the shopkeeper.
fn advice(error: &CallError) -> &'static str {
    match error {
        CallError::NoAddress { .. } => "check the address, and the network of this computer",
        CallError::HungUpAtTheDoor | CallError::Silence => "try again in a minute",
        CallError::Refused => "ask the warehouse to put the key of this till in its list",
        CallError::AnotherDay => "look at the clocks of the two computers",
        CallError::SomebodyElse => "compare the key of the warehouse with them, by telephone",
        _ => "call whoever looks after this program",
    }
}

fn main() {
    let error = CallError::Refused;
    println!("{error}: {}", advice(&error));
    assert!(!error.may_have_been_heard());
}
```

In the tables, the column "Heard?" is the answer of `may_have_been_heard()`: `false` when nobody has heard the last thing that you said, `true` when they may have. Before you repeat an order, read [this](ask-and-answer.md#when-there-is-a-doubt).

## The call does not begin

| `CallError` | It means | Heard? | Do |
| --- | --- | --- | --- |
| `SomebodyElse` | another key answers than the one you expect: another program, another name of program, somebody in the middle, or a public key that changed on its way to you. They were told nothing | `false` | compare the [`fingerprint`](keys.md#check-a-public-key-that-came-by-mail) with its owner, and the name of the program at both ends |
| `WelcomeChanged` | with `call_and_say` alone: the first word had left, and what came back was changed, or comes from somebody else | `true` | ask what happened before you say it again |
| `Refused` | the other end does not let us in, and does not say why | `false` | give it your public key, and look at the two clocks |
| `AnotherDay` | its keys of the day are for another day than ours | `false` | set the clock that is wrong. When both are right, somebody shows old keys that they stole |
| `HungUpAtTheDoor` | the line ended before the call began: the door is full, it is another program, or something on the way changes what passes | `false` | call again later, and check the address |
| `KeysNotReady` | with `within` alone: signing our keys of the day took the whole time | `false` | call `prepare` when the program starts, and add the feature `fast-signatures` |
| `NotOurs` | another kind of program answers there | `false` | check the address and the port |
| `AnotherVersion` | the other end speaks this other version of the protocol | `false` | take the same version of the crate at both ends |
| `NoAddress` | no computer has this address, or none answers; `kind` says which | `false` | check it: it has a port, as `my-house.example:7100` |

## During the call

After `Declined`, `AnotherWord`, `Silence` and `TooLong`, the call goes on. It has ended after the others.

| `CallError` | It means | Heard? | Do |
| --- | --- | --- | --- |
| `Declined` | the other end says no, with these words | `true` | show them, or ask something else |
| `AnotherWord` | another word came than the one you waited for; it gives both | `true` | correct one of the two programs, or take any word with `hear_any` |
| `Silence` | nothing whole came in time, or what we say is not taken | `true` | `hear` again, or hang up |
| `HungUp` | the other end has said goodbye | `true` | `hang_up` too: that is how a call ends |
| `NotAllHeard` | it said goodbye without hearing our last messages, or is slow and had not heard them yet; `messages` counts them | `true` | ask what it heard, in another call, before you say them again |
| `Cut` | the line ended without a goodbye | `true` | call again, and ask what happened |
| `Changed` | something was changed on the way, or was not made for this call | `true` | call again. If it comes back, somebody or something on the line changes what passes |
| `Stream` | the system refuses to read or to write | `true` | see its kind |
| `TooLong` | a message above one mebibyte, or a word above 255 bytes. It did not leave | `false` | cut it in pieces |

## Of your own computer

| `CallError` | It means | Heard? | Do |
| --- | --- | --- | --- |
| `KeyFile` | a key file cannot be used: [see below](#of-a-key-file) | `false` | what the problem says |
| `NoRandomness` | the system gives no random bytes | `false` | make no call, and look at the system |
| `BadSignature` | our keys were damaged in the memory, or the processor computed them wrong. Nothing of it was shown | `false` | start the program again. If it comes back, test the memory of the computer |

## For the one who answers

`serve` gives these to your function, in place of the caller. They were told that they are refused, or nothing.

| `CallError` | It means | Do |
| --- | --- | --- |
| `NotInTheList` | this key is not in the list. The caller has proved that it is theirs | nothing, or add it if you know its [`fingerprint`](keys.md#check-a-public-key-that-came-by-mail) |
| `NotSigned` | somebody shows this key, and it has not signed what they show | nothing: they are not its owner |
| `NoPlaceFor` | this person has too many calls open, or the house is full. They call again by themselves | look for a program that forgets to hang up. If there is none, somebody has stolen their keys of the day |
| `OthersRefused` | this many more were refused while your function was busy | write the reasons down faster |
| `GoneBeforeTheirName` | a stranger left without saying who they are, or their place was needed | nothing |
| `ListNotRead` | the list of those who may call could not be read; `why` says which file | repair it: until then, nobody new comes in |

## Of a key file

`KeyFileError` has the `path` of the file, and one of these problems:

| `KeyFileProblem` | It means | Do |
| --- | --- | --- |
| `System` | the system does not read the file, or does not write it | see its kind: `NotFound`, `PermissionDenied` |
| `NotAKey` | it holds something else than a key | take the right file |
| `Damaged` | the two halves of the secret key do not go together | take your copy of it, or make another key |
| `PublicInPlaceOfSecret` | this is `ana.public`, and `ana.secret` is needed | give the other one |
| `SecretInPlaceOfPublic` | this is `ana.secret`, and `ana.public` is needed | give the other one. If somebody sent it to you, they need a new key |
| `OthersCanRead` | other accounts of this computer can read this secret | on Linux and macOS, `chmod 600 ana.secret`. If somebody may have read it, make another key |
| `OthersReadTheFolder` | the folder opens to others all that is made in it. No secret was written | [take a folder of your own](keys.md#the-folder-of-a-secret-key) |
| `AlreadyThere` | there is a key of this name | use it, or take another name |
| `NoName` | the name is empty, or ends as a folder | give a name, as `ana` |
| `NameWithAnEnding` | the name has the ending of one of the two files | give `ana`, and not `ana.secret` |
