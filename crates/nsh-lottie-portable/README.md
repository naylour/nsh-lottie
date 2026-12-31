# nsh-lottie-portable

Reserved portable renderer backend boundary for [`nsh-lottie`](https://crates.io/crates/nsh-lottie).

Desktop/cross-platform rendering is **not implemented yet**. Applications should depend on
`nsh-lottie`, which reports `UnsupportedBackend` for `Backend::Portable`.

## License

Licensed under [MIT](LICENSE).
