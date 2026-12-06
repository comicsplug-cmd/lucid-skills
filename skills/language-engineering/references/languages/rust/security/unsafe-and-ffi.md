> Source: The Rustonomicon; `std::ptr` safety documentation; cargo-audit and Miri docs.
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition, 1.75+

# Unsafe and FFI

## The safety contract

Every `unsafe` block states its invariant and why the code upholds it:

```rust
// SAFETY: `ptr` came from `Vec::as_ptr` on `buf`, `buf` is not mutated while this
// slice lives, and `len` is the vector's length, so the range is in bounds and aligned.
let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
```

- If the invariant cannot be stated in two sentences, the block is wrong.
- `unsafe` is a promise the compiler cannot check. A comment is the only artefact that makes the
  promise reviewable.
- Prefer a safe abstraction with a small `unsafe` core over `unsafe` scattered through call sites.

## The five things `unsafe` lets you do

1. Dereference a raw pointer.
2. Call an `unsafe` function (including FFI).
3. Access or modify a mutable static.
4. Implement an `unsafe` trait.
5. Access a union field.

Anything else that feels dangerous — data races, aliasing, uninitialised memory — is not "allowed" by
`unsafe`; it is still undefined behaviour. `unsafe` removes the check, not the rule.

## Undefined behaviour that compiles

| Bug | Why it is UB, not "just wrong" |
|---|---|
| Two `&mut` to the same data | The optimiser assumes uniqueness and may reorder loads |
| Reading uninitialised memory | `MaybeUninit::assume_init` on unset data |
| Dangling reference after `Vec` realloc | Capacity growth moves the buffer |
| `transmute` between layouts | Size and alignment may match while validity does not |
| Data race | Not a race "you got lucky with"; it is UB even if the value looks right |

## FFI boundary rules

- **`#[no_mangle] pub extern "C"`** on the exported side; `extern "C" { ... }` on the imported side.
- **Never let a panic cross the boundary.** Wrap the body in `catch_unwind` and return an error code;
  unwinding into C is UB.
- **Ownership must be explicit.** Who frees the returned pointer, with which allocator? State it in the
  header and mirror it in a safe wrapper.
- **Strings differ**: C strings are NUL-terminated and not UTF-8. Convert at the boundary
  (`CStr`/`CString`), validate encoding, and never assume.
- **Structs passed across the boundary need `#[repr(C)]`**; the default Rust layout is unspecified.
- Wrap every raw FFI surface in a safe Rust API, and keep the `unsafe` inside that module.

## Verification tools

| Tool | Catches |
|---|---|
| `cargo miri test` | Aliasing violations, UB in `unsafe`, uninitialised reads |
| `cargo clippy` | Some `unsafe` misuse; `undocumented_unsafe_blocks` enforces the comment |
| `cargo audit` | Known-vulnerable dependencies |
| AddressSanitizer | Out-of-bounds and use-after-free across the FFI boundary |
| `loom` | Concurrency interleavings in custom synchronisation |

Miri covers what it covers; concurrent aliasing bugs may still escape. "Miri passes" is evidence, not
proof.

## Dependency surface

- Every dependency is code you ship. Prefer few, maintained, widely used crates.
- Pin and lock; a floating version range means an unreviewed third party ships in your next build.
- Check the maintainer and last-publish date before adding a crate; ownership transfer is a known
  attack path.
- `cargo deny` for licences and duplicate versions; `cargo audit` for advisories, in CI.
