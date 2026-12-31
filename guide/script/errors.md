<!-- title: Bitcoin script errors explained: bitcoin2050-script -->
<!-- description: Every script error of Bitcoin explained, from EVAL_FALSE to TAPSCRIPT_VALIDATION_WEIGHT: what broke, and whether it matters to a block or to relay only. -->
# Errors

Every error is an enum that you can match on, and says in one line what is wrong when you print it.

## Which error, and what to do

| Error | It means | Do |
| --- | --- | --- |
| `InputError::Script` | the input is invalid | refuse the transaction, and any block that holds it |
| `InputError::InputIndexOutOfRange` | the transaction has no such input | correct your program: this is no verdict |
| `InputError::SpentOutputCount` | the spent outputs are not one for each input | give them all: this is no verdict |
| `SignatureHashError::SpentOutputCountMismatch` | the spent outputs are not one for each input | give them all, in the order of the inputs |
| `SignatureHashError::InputIndexOutOfRange` | the transaction has no such input | correct your program |
| `SignatureHashError::UndefinedTaprootHashType` | taproot has no such hash type | use `0x00` to `0x03`, or `0x81` to `0x83` |
| `SignatureHashError::TaprootSingleWithoutOutput` | `SIGHASH_SINGLE`, and no output at the position of the input | sign with another hash type |
| `ScriptFlagsError`, `FlagCombinationError` | a rule was asked without the one it needs | add the rule it names |
| `CommitmentError` | a script or a control block does not belong to the output | do not send money there |
| `SignatureError` | one signature, checked alone, is wrong | see its variant: the key, the signature or the match |

A verdict needs care in one case. An input that fails under `VerificationFlags::STANDARD` may still be valid in a block. Before you punish whoever sent it, judge it again under the rules of the next block.

## Script errors, in a block

`ScriptError::name` gives these names. The first rule broken decides.

### The end of the script

| Name | What happened |
| --- | --- |
| `EVAL_FALSE` | the script ran, but left false on top of the stack, or nothing; a wrong signature often ends here |
| `CLEANSTACK` | a witness script left more than one element; to be relayed, any script must leave only one |
| `OP_RETURN` | `OP_RETURN` ran |
| `VERIFY` | `OP_VERIFY` found false |
| `EQUALVERIFY` | two elements differ: often a key that does not match its hash |
| `NUMEQUALVERIFY` | two numbers differ |
| `CHECKSIGVERIFY` | the signature is wrong |
| `CHECKMULTISIGVERIFY` | the signatures are wrong, or not enough |

### Signatures and keys

| Name | What happened |
| --- | --- |
| `SIG_DER` | the signature is not strict DER (BIP66) |
| `SIG_NULLDUMMY` | the extra element that a multisig consumes is not empty (BIP147) |
| `SIG_COUNT` | a multisig asks for a negative number of signatures, or for more than it has keys |
| `PUBKEY_COUNT` | a multisig has a negative number of keys, or more than 20 |
| `SCHNORR_SIG` | a BIP340 signature is wrong |
| `SCHNORR_SIG_SIZE` | a BIP340 signature has neither 64 nor 65 bytes |
| `SCHNORR_SIG_HASHTYPE` | its hash type is unknown, is `0x00` written out, or signs an output that is not there |

### Form and limits

| Name | What happened |
| --- | --- |
| `BAD_OPCODE` | an unknown opcode ran, or a push is cut by the end of the script |
| `DISABLED_OPCODE` | an opcode disabled long ago is there, even where it never runs |
| `INVALID_STACK_OPERATION` | an operation needs more elements than there are |
| `INVALID_ALTSTACK_OPERATION` | the alternate stack is empty |
| `UNBALANCED_CONDITIONAL` | an `OP_IF` is never closed, or an `OP_ELSE` or `OP_ENDIF` has no `OP_IF` |
| `SCRIPTNUM` | a number is too long; to be relayed, it must also be in its shortest form |
| `SCRIPT_SIZE` | the script has more than 10,000 bytes |
| `PUSH_SIZE` | an element has more than 520 bytes |
| `OP_COUNT` | more than 201 operations |
| `STACK_SIZE` | more than 1,000 elements |

### Lock times

| Name | What happened |
| --- | --- |
| `NEGATIVE_LOCKTIME` | the script asks for a negative lock time |
| `UNSATISFIED_LOCKTIME` | it is too early, or the transaction does not say what the script asks for |

### P2SH and segwit

| Name | What happened |
| --- | --- |
| `SIG_PUSHONLY` | the scriptSig of a P2SH input does more than push data |
| `WITNESS_PROGRAM_MISMATCH` | the script given does not have the hash that the output holds |
| `WITNESS_PROGRAM_WITNESS_EMPTY` | the witness is empty |
| `WITNESS_PROGRAM_WRONG_LENGTH` | a program of version 0 has neither 20 nor 32 bytes |
| `WITNESS_MALLEATED` | the scriptSig of a segwit input is not empty |
| `WITNESS_MALLEATED_P2SH` | the scriptSig does more than push the witness program |
| `WITNESS_UNEXPECTED` | there is a witness, and nothing asked for it |

### Taproot and tapscript

| Name | What happened |
| --- | --- |
| `TAPROOT_WRONG_CONTROL_SIZE` | the control block does not have 33 bytes plus a multiple of 32, up to 4,129 |
| `TAPSCRIPT_VALIDATION_WEIGHT` | more signatures than the size of the witness pays for |
| `TAPSCRIPT_CHECKMULTISIG` | the old multisig does not exist in tapscript: use `OP_CHECKSIGADD` |
| `TAPSCRIPT_MINIMALIF` | the condition of an `OP_IF` is neither empty nor `0x01` |
| `TAPSCRIPT_EMPTY_PUBKEY` | a signature is checked with an empty key |

## Script errors, for relay only

A block may break these. They come only from the flags of `VerificationFlags`, never from `verify_input`:

| Name | What happened |
| --- | --- |
| `MINIMALDATA` | a push is not in its shortest form |
| `SIG_HIGH_S` | the S of a signature is in the upper half |
| `SIG_HASHTYPE` | the hash type is unknown |
| `PUBKEYTYPE` | a key is neither compressed nor uncompressed |
| `WITNESS_PUBKEYTYPE` | a key of a segwit script of version 0 is not compressed |
| `NULLFAIL` | a check failed with a signature that is not empty |
| `MINIMALIF` | the condition of an `OP_IF` of a segwit script of version 0 is neither empty nor `0x01` |
| `OP_CODESEPARATOR` | an old script holds this opcode |
| `SIG_FINDANDDELETE` | an old script holds the signature that is checked in it |
| `DISCOURAGE_UPGRADABLE_NOPS` | an opcode kept for later ran |
| `DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM` | the output has a witness version kept for later |
| `DISCOURAGE_UPGRADABLE_TAPROOT_VERSION` | the leaf has a version kept for later |
| `DISCOURAGE_UPGRADABLE_PUBKEYTYPE` | a tapscript key has a size kept for later |
| `DISCOURAGE_OP_SUCCESS` | the tapscript holds an opcode kept for later, which makes it valid |
