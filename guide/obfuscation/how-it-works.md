<!-- title: How the xor.dat obfuscation of Bitcoin nodes works -->
<!-- description: The mask of Bitcoin block files is an exclusive or with eight bytes: how a part is read alone, why it is no encryption, and what each key file error means. -->
# How it works

## The mask

The key has eight bytes. Byte `i` of a file is combined with byte `i mod 8` of the key, by an exclusive or. The same operation twice gives the file back, and any part can be read alone if you know where it starts.

The crate works on eight bytes at a time, with the key turned to the place where the part starts.

A key of zeros masks nothing: this is `ObfuscationKey::NONE`. `ObfuscationKey::random` never gives it.

## Safety

- **This is not encryption.** The key is beside the files. Even without it, eight bytes are found at once from any file whose start is known.
- **It promises one thing**: a stranger who does not know your key cannot choose the bytes that end up on your disk, so they cannot make them look like a virus on purpose. By chance, it is possible and most unlikely.
- **Without the key, the files read as noise.** Copy it with them: to work it out again takes a file whose start is known.
- **Reading a key file** takes nine bytes at most, whatever the file is.

If the crate loses a key it said it wrote, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/obfuscation), not an issue.

## Errors

| `KeyFileError` | It means | Do |
| --- | --- | --- |
| `WrongLength` | the file does not have exactly eight bytes | it is damaged, or is not a key: take the copy that goes with your files |
| `NotAFile` | a pipe, a socket or a device has the name of the key | give the path of a file |
| `LinkToNothing` | the key is a link, and the file it leads to is not there | the disk of the key may be away: bring it back, and do not make another key |
| `FileSystem` | the system refused; the path and the kind are in the error | when creating, `AlreadyExists` means that there is a key: read it |
| `RandomSourceFailed` | the system gave no random bytes | do not start |

There is no error for a wrong key: the bytes that come out are only different. Check the first ones, as the example of [Read a masked file](read-a-masked-file.md) does.
