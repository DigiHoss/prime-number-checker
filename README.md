# prime_checker

A CLI tool to check whether a positive integer is prime, written in Rust.

Summary

- Reads a positive integer from the user and reports whether it is a prime number.
- Uses a simple algorithm checking divisibility up to sqrt(n).

Build

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```

Example

- Input: 7 -> Output: 7 is a prime number
- Input: 12 -> Output: 12 is not a prime number

Notes / Next steps

- Add unit tests around the is_prime function.
- Consider optimizing prime checking (skip even numbers as already done; testing only odd divisors up to sqrt(n); use segmented sieve for bulk checks).

License

MIT — see LICENSE file.
