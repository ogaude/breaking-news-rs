# breaking-news-rs 🚨

Random breaking AI news generator. **Zero dependencies. Zero facts.**

Writing AI hype by hand takes 10 minutes. By the time you hit "Post", JEPA has been solved. Twice.
This automates it.

## Run

```sh
cargo run --release
```

or without Cargo:

```sh
rustc src/main.rs -o breaking-news && ./breaking-news
```

## Sample output (real, not cherry-picked)

```
Not a drill. A sentient spreadsheet just centered a div using a potato as GPU. Agree? 
Let that sink in. A student just beat every benchmark on a Friday at 5 PM. It's 9:14 AM. 
Stop scrolling. A LinkedIn influencer just solved JEPA on a Friday at 5 PM. Physics has been notified. 
🚨 BREAKING: A pigeon with GPU access just replaced all consultants on a Minitel. Here's why it matters. 🧵 
Game over. A 2 GB toaster just found the question to 42 in pure CSS. It's 9:14 AM. 
```

## How it works

Every headline in your feed follows the same recipe:

1. A hook
2. Someone unlikely
3. A miracle
4. An absurd method
5. A reason to panic

Five lists of 20 phrases, a xorshift64 seeded by the clock, one loop.
That's 3.2 million possible headlines, about enough for a week of AI news.

## Security

Now **post-quantum**. The seed is hardened with ROT13, followed by ROT51, for a full 64 bits of rotation.
Shor's algorithm was given the output and found nothing to factor. Grover's found the question to 42.
Migration guide: do nothing. The headlines are exactly as unreliable as before.

## Contributing

PRs adding phrases welcome. Facts will be rejected.

## Disclaimer

Memory safe. Not truth safe. The borrow checker has no opinion on your sources.
Any resemblance to your feed is purely algorithmic.

## License

MIT
