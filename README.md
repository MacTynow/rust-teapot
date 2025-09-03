Just a quick thing for fun after reading about [error 418](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Status/418).

Building multi-targets can be a pain with rust, I ended up using [cross](https://github.com/cross-rs/cross?tab=readme-ov-file) which uses docker under the hood and solved all my problems.

[Building for raspberry pi](https://medium.com/swlh/compiling-rust-for-raspberry-pi-arm-922b55dbb050): use the `armv7-unknown-linux-gnueabihf` target.