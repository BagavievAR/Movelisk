# Third-party notices

## Distribution status

Movelisk has no public binary release. The initial Cargo workspace contains
only Movelisk packages. Before distributing a build, review the actual files
and linked components, including the Rust standard library, MSVC runtime and
any assets, then include all applicable license texts and attribution in both
the portable and installer packages.

## Build and CI tools

- [GitHub Actions Checkout v7.0.1](https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1)
  runs on the GitHub runner only. Copyright (c) 2018 GitHub, Inc. and contributors.
  [MIT license](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/LICENSE).
  Its [dependency notices](https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1/.licenses/npm)
  remain upstream. The action is referenced by commit and is not included in
  the Movelisk executable.
- [Rust 1.101.0](https://github.com/rust-lang/rust/blob/1.101.0/COPYRIGHT)
  supplies the build toolchain. Consult the installed toolchain's
  `share/doc/rust/COPYRIGHT-library.html` for standard library notices.
