# Changelog

All notable changes to rompom. Format inspired by [Keep a Changelog], versions follow
[SemVer]. Generated from [Conventional Commits] by git-cliff — do not edit by hand,
run `just changelog` instead.

Entries for **v0.15.0 and earlier** were written by hand before this repository adopted
git-cliff; they are preserved verbatim, with far more detail, in
[`CHANGELOG-legacy.md`](./CHANGELOG-legacy.md).

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/
[SemVer]: https://semver.org/
[Conventional Commits]: https://www.conventionalcommits.org/

## [0.23.0] — 2027-01-02

### Bug fixes

- **package**: Point OpenBOR's description.xml at the .pak Batocera launches (#63) ([`82e0b42`](https://github.com/gfriloux/rompom/commit/82e0b4236f28f4a4786c3416a6ff0debfe9730f2))
- **nix**: Link the static binary against nixpkgs OpenSSL ([`a41b1c7`](https://github.com/gfriloux/rompom/commit/a41b1c77af2f1eab97caa73abcd2968c3c0e928c))
- **ui**: Iterate media dots directly instead of indexing ([`d6063e4`](https://github.com/gfriloux/rompom/commit/d6063e4fbad1617e33b850e9f5719f1b388dc96d))
- **deps**: Clear fixable RustSec advisories and ignore the reqwest 0.11 stack ([`bd44530`](https://github.com/gfriloux/rompom/commit/bd44530c1c0e8196d2b79dc9c5361ca9a40c5c05))

### Documentation

- **plans**: Plan the move from serde_yaml to serde-saphyr ([`315b976`](https://github.com/gfriloux/rompom/commit/315b976f026317befd7f0c3c8e36c9286acd7b81))
- **procedure**: Fix what the closing review found ([`c9692b8`](https://github.com/gfriloux/rompom/commit/c9692b8b034ee8539618f57a762a8fbca53a289a))
- **procedure**: Record that OpenSpec is not rompom's planning process ([`5d19d47`](https://github.com/gfriloux/rompom/commit/5d19d47129ab710e35e19e588f589d07c2e21a77))
- **procedure**: Arbitrate the superpowers skills ([`f0ccb04`](https://github.com/gfriloux/rompom/commit/f0ccb04ec12b21657319f110d9d4eed2e7d94b83))
- **procedure**: Extend the plan template with constraints and interfaces ([`f6ca397`](https://github.com/gfriloux/rompom/commit/f6ca397b2b8e94035463f25afe61ec77cf8688d8))
- **procedure**: Close a branch with one fresh review and a committed ledger ([`05a3050`](https://github.com/gfriloux/rompom/commit/05a30501dbab1ed7701d21f389410ba5b16c3d74))
- **procedure**: State what the test law binds and what it does not ([`4635518`](https://github.com/gfriloux/rompom/commit/4635518f66fbbf0c975dbdddcc442d45808d7b10))
- **procedure**: Require a root cause before a fix and evidence before a claim ([`a0535ad`](https://github.com/gfriloux/rompom/commit/a0535ad9181b72a2cdc94fadd74c07889ddfc14d))
- **procedure**: Let Claude run the git flow under the interactive batch rule ([`5e12aac`](https://github.com/gfriloux/rompom/commit/5e12aac44b236afdde8a01647a6ff37a7508a5f7))
- **procedure**: Size a change before planning it ([`1e6db0d`](https://github.com/gfriloux/rompom/commit/1e6db0de792b1c93f91fd7d2962ae3cf80c134b3))

### Tests

- **state**: Pin the YAML files written before the parser change ([`c2470b2`](https://github.com/gfriloux/rompom/commit/c2470b238e7511017c5a1fb838752b377223064d))
- **package**: Pin template whitespace control byte for byte ([`280b47a`](https://github.com/gfriloux/rompom/commit/280b47ae246b9d9f66206c49c568256ebde94f02))

### Miscellaneous

- **state**: Read a state.yml of any length, and keep the last of a repeated key ([`abd017a`](https://github.com/gfriloux/rompom/commit/abd017ab457c71ddb25b421ab3869a3b86bd1eca))
- **conf**: Parse and migrate the configuration with serde-saphyr ([`289eeee`](https://github.com/gfriloux/rompom/commit/289eeee09f38a20983595a3596ac40aabb923a6d))
- **state**: Read and write state.yml and run.yml with serde-saphyr ([`a4e14cb`](https://github.com/gfriloux/rompom/commit/a4e14cb34caafa643d9f2de1aa1e2b0fbcedb3ca))
- **audit**: Point the way out to issue #60 ([`d667b41`](https://github.com/gfriloux/rompom/commit/d667b416fc792866ac34b022fea252fbaf618be8))
- **audit**: Accept the chrono and unsafe-libyaml unmaintained advisories ([`670f207`](https://github.com/gfriloux/rompom/commit/670f207e764a5b89e4443dc1debe5d6f79a060cc))
- **plans**: Settle the two items left to the maintainer ([`da1fad2`](https://github.com/gfriloux/rompom/commit/da1fad24df776b038d2c10c44f6afef22a5d8270))
- **plans**: Record the closing review and its fix pass ([`ced7213`](https://github.com/gfriloux/rompom/commit/ced7213e3385d91ce01efd4406e732a7a86cb47c))
- **plans**: Record the superpowers arbitration chantier ([`00a9d91`](https://github.com/gfriloux/rompom/commit/00a9d9115baf318db0763f9cf7cca8108ba01ba6))

### Dependencies

- **deps**: Drop serde_yaml and unsafe-libyaml ([`684976b`](https://github.com/gfriloux/rompom/commit/684976b29798e33f64f50da200190ccb01d86df3))
- **deps**: Drop chrono, format release dates by hand (#64) ([`cf3e937`](https://github.com/gfriloux/rompom/commit/cf3e937f1d4a1398949cd1c056d793c8debaa581))
- **deps**: Update Rust crate serde_json to v1.0.158 ([`3d577ef`](https://github.com/gfriloux/rompom/commit/3d577efbe328cb48a027ba73c99b601da1d87b83))
- **deps**: Update cachix/install-nix-action action to v32 ([`9123727`](https://github.com/gfriloux/rompom/commit/91237275b4409cd45dcd37fd2a7475e74209a3f6))
- **deps**: Lock file maintenance ([`ad0f952`](https://github.com/gfriloux/rompom/commit/ad0f9526df40f21726087484993793aa0384fa7b))
- **deps**: Update minijinja to v3 ([`e56ea95`](https://github.com/gfriloux/rompom/commit/e56ea95d1aab0e14743b5121239cca138a9def6a))
- **deps**: Update Rust crate dirs to v7 ([`e653bd1`](https://github.com/gfriloux/rompom/commit/e653bd1798f230f78963433222e21030afdf8c27))
- **deps**: Update Rust crate quick-xml to 0.43.0 ([`afcb782`](https://github.com/gfriloux/rompom/commit/afcb782b250aeab1653b46c8a73db34a5e049f8a))
- **deps**: Update Rust crate serde to v1.0.230 ([`6afa3b0`](https://github.com/gfriloux/rompom/commit/6afa3b0ad11ca37daea58025b9fc266dfaa5e3c6))
- **deps**: Update Rust crate ctrlc to v3.5.4 ([`18ed73b`](https://github.com/gfriloux/rompom/commit/18ed73b2f0bd5f1ae86a93284bab0f06ea50e6ca))
- **deps**: Update Rust crate openssl to v0.10.83 ([`da30b8d`](https://github.com/gfriloux/rompom/commit/da30b8d1d2541285721848f0fd8767e6b024612e))
- **deps**: Update Rust crate crossbeam-channel to v0.5.17 ([`f13af54`](https://github.com/gfriloux/rompom/commit/f13af54e366cc1153a1099f6c016ee4172ee4755))
- **deps**: Update Rust crate crc32fast to v1.5.6 ([`01f4e8b`](https://github.com/gfriloux/rompom/commit/01f4e8bf562a41db7bb2f31ee10e1938bb5b1331))
- **deps**: Update Rust crate minijinja to v2.24.0 ([`7de1f91`](https://github.com/gfriloux/rompom/commit/7de1f91bebf5a10edc6073872cadbb66cd971691))
- **deps**: Update Rust crate chrono to v0.4.46 ([`c003bad`](https://github.com/gfriloux/rompom/commit/c003bad6d91980f2c0b511991acde3db14d6bf32))
- **deps**: Move to reqwest 0.12 and drop the rustls 0.21 audit ignores ([`62da394`](https://github.com/gfriloux/rompom/commit/62da3941ed0659fc6e371105f1450bd282ca5b47))

## [0.22.0] — 2026-08-13

### Features

- **ui**: Retry failed ROMs from the end-of-run screen with r and R ([`aaacffd`](https://github.com/gfriloux/rompom/commit/aaacffd343f65f05302ac87ace08489dffb3f89b))

### Bug fixes

- **pipeline**: Let a ROM ScreenScraper cannot find reach the identification modal ([`ad928c7`](https://github.com/gfriloux/rompom/commit/ad928c7507ff92401b729a51154e46cdf156e174))
- **cli**: Do not write run.yml when Ctrl-C lands on the end-of-run report ([`11398ac`](https://github.com/gfriloux/rompom/commit/11398ac23997d605a295117c363a6a0695e97424))
- **ui**: Drop a duplicate retry request instead of running an extra round ([`154bdcc`](https://github.com/gfriloux/rompom/commit/154bdccdf8d6b3f851dd4f004d4d96012b8e8b88))

### Refactoring

- **pipeline**: Make the worker pool a round that can be run again ([`f68b664`](https://github.com/gfriloux/rompom/commit/f68b6646871cce33ff6e8e91e623a1d6c3927c1a))

### Documentation

- Hand off the screenscraper empty-search parse failure ([`ccd2e7f`](https://github.com/gfriloux/rompom/commit/ccd2e7fcbdf63697420799db39d8bbc7a0013c2d))
- Close the r/R retry item of the P3 roadmap ([`efc3599`](https://github.com/gfriloux/rompom/commit/efc35998aab32e81958ade7aab19967c6c56e9f1))

### Miscellaneous

- **plans**: Record the manual identification test after screenscraper v0.8.1 ([`1f9904c`](https://github.com/gfriloux/rompom/commit/1f9904c3aeb705a78cdcf0e2b55f0ad9a97860fd))
- **plans**: Record the v0.22.0 manual runs ([`83ac122`](https://github.com/gfriloux/rompom/commit/83ac12245efdf877c6cedeb0158e3eb4541870ea))
- **plans**: Plan the v0.22.0 retry of failed ROMs ([`f326451`](https://github.com/gfriloux/rompom/commit/f326451ee2ef73e7194037cd95dadca2fc5f5847))

## [0.21.0] — 2026-08-12

### Features

- **pipeline**: Fall back to the API when the public media path is gone ([`802f47a`](https://github.com/gfriloux/rompom/commit/802f47ad6ae3325d5691a9c028665f7c9cba6426))

### Bug fixes

- **package**: Take the media file name from the URL ScreenScraper hands back ([`a0f66cd`](https://github.com/gfriloux/rompom/commit/a0f66cdfa072a916ff2ab3da5df5a4b28cb2098d))
- **package**: Name the description.xml assets like the files on disk ([`5fbf2a8`](https://github.com/gfriloux/rompom/commit/5fbf2a8917002babeb385e80845e277f7176e7ee))
- **pipeline**: Catch a wait_for underflow before it hangs the run ([`614a383`](https://github.com/gfriloux/rompom/commit/614a383fb9105ae1f0ac778ec2daa5f06441f742))

### Performance

- **pipeline**: Schedule retries in the queue instead of parking a worker ([`43faf95`](https://github.com/gfriloux/rompom/commit/43faf95abf9026f30c153c16185e0cb9f8693587))
- **pipeline**: Let the semaphore sleep until it is released or cancelled ([`0251b94`](https://github.com/gfriloux/rompom/commit/0251b94365ed5945fedffc04b1e0f4d9c89cf321))

### Refactoring

- **pipeline**: Share the disc loop between the copy and download handlers ([`cfeae9d`](https://github.com/gfriloux/rompom/commit/cfeae9d48b02b18953dadf5152c7d81aa30d4c47))
- **pipeline**: Decide rom_unchanged in one place ([`46475bb`](https://github.com/gfriloux/rompom/commit/46475bb4286c9e8af333787b25f1ae14a054effb))
- **pipeline**: Read the media list from the shared table ([`b7e3c5a`](https://github.com/gfriloux/rompom/commit/b7e3c5a0e114f8dc3411f5d64730207e2104c55b))
- **package**: List the eight media assets once, in the on-screen order ([`f27da65`](https://github.com/gfriloux/rompom/commit/f27da65404882095dd7e64b610cdc6e612d5e61c))

### Documentation

- Record the media file name fix and the API fallback ([`d0d68ea`](https://github.com/gfriloux/rompom/commit/d0d68ea51617fbc4666bf9f3f10d60cec8f552d2))
- Record the dedup and concurrency batch in the roadmap ([`196394b`](https://github.com/gfriloux/rompom/commit/196394b9b9f206e103e9d0857627e85a4d9ea095))

### Tests

- **pipeline**: Keep the wait_for underflow test out of release builds ([`89eac94`](https://github.com/gfriloux/rompom/commit/89eac94452cdaaa131f7d196f3e4201ab523d3d1))
- **package**: Snapshot the generated PKGBUILD ([`34b019e`](https://github.com/gfriloux/rompom/commit/34b019e2b8529b9c78a008cfd2ac9e21baee9360))

### Miscellaneous

- **plans**: Record the v0.21.0 checks that were actually run ([`1c3855a`](https://github.com/gfriloux/rompom/commit/1c3855adde1758a69f46e3029c9d5533de64090b))
- **plans**: Record M9 — the Castlevania III manual comes through ([`bfe6a92`](https://github.com/gfriloux/rompom/commit/bfe6a92ca275899ba13acc88a979bebb434be421))
- **plans**: Plan v0.21.0 — one media table, and a backoff that stops parking a worker ([`5744cd9`](https://github.com/gfriloux/rompom/commit/5744cd9b4832f281b929e319f67f44ca86742aed))

## [0.20.1] — 2026-08-12

### Refactoring

- **conf**: Drop a redundant reference in the lang block rewrite ([`9163c97`](https://github.com/gfriloux/rompom/commit/9163c97bbace4ab4bcbbaf701ae3cf827b4dad79))
- **ui**: Let std express the guarded divisions and the tally sort ([`f06ee0b`](https://github.com/gfriloux/rompom/commit/f06ee0b3e799418d500b796948a5fb24b3930b2d))

### Continuous integration

- Group the updates that only compile together and hold reqwest to the libs ([`466f889`](https://github.com/gfriloux/rompom/commit/466f8890c0437527b19f51506de664850e263656))

### Dependencies

- **deps**: Refresh Cargo.lock and flake.lock ([`a7fe4fc`](https://github.com/gfriloux/rompom/commit/a7fe4fce7940126611a2b2cc697437cfe352d850))
- **deps**: Update snafu to 0.9 ([`4c93121`](https://github.com/gfriloux/rompom/commit/4c931211f2cdc94ce9a5f610499ffc6b5815cef7))
- **deps**: Update ratatui to 0.30 and crossterm to 0.29 in one tree ([`c7e8821`](https://github.com/gfriloux/rompom/commit/c7e8821b7053c13e7f2c431084118246edd63bc4))
- **deps**: Move sha1 and md-5 to 0.11 together, digest 0.11 needs both ([`1f5dbe3`](https://github.com/gfriloux/rompom/commit/1f5dbe365f40ad44ea9378d2614ec000d24ed1c6))
- **deps**: Update crossbeam-channel, glob, minijinja, openssl, serde and serde_json ([`5998717`](https://github.com/gfriloux/rompom/commit/5998717950498acc94c942f3ca0864b2a1ba673d))

## [0.20.0] — 2026-08-12

### Features

- **ui**: Show how far a download has got ([`26b9f22`](https://github.com/gfriloux/rompom/commit/26b9f229b985d27d8baa5cf0074305dbe6589555))

### Bug fixes

- **pipeline**: Stop emptying the Rom to work on it ([`020b53b`](https://github.com/gfriloux/rompom/commit/020b53bab28938ea7bede7f6809789044104ec1b))
- **package**: Put the media region in parentheses, where the server wants it ([`ecab2aa`](https://github.com/gfriloux/rompom/commit/ecab2aa178b47094672f5db933a3cf5d0c22d034))
- **pipeline**: Download media from the public path, not through the API ([`28ef93c`](https://github.com/gfriloux/rompom/commit/28ef93cd971214274057fdb2ff61abb0bd4110ae))
- **ui**: Keep the ROM cell showing the ROM, not the last media ([`8e8d682`](https://github.com/gfriloux/rompom/commit/8e8d6826fd0e640b4713ad3377c9cda588c40942))
- **package**: Stop looking for a file named "*.pdf," ([`be16a78`](https://github.com/gfriloux/rompom/commit/be16a7869b26c08bd97e7ab44e4cb8342292ea1e))
- **package**: Create the ROM data directory with the mode it asks for ([`433455f`](https://github.com/gfriloux/rompom/commit/433455f34fd5264e0c9090ea4911fcd67b873db6))
- **package**: Read the media slug without swallowing what follows it ([`44d5ad0`](https://github.com/gfriloux/rompom/commit/44d5ad00bd6cdfe354ffc4cdece452fea0cf7126))
- **pipeline**: Stop printing the ScreenScraper media URL, credentials and all ([`f31727a`](https://github.com/gfriloux/rompom/commit/f31727a3d7a3172d7d40cd5d0f5d0edc090ceb62))

### Refactoring

- **package**: Drop Package.name, a second copy of Package.rom ([`5e1bad7`](https://github.com/gfriloux/rompom/commit/5e1bad79f2e6ab68101e2940b38ab948dbbaf70a))
- **pipeline**: Drop the step payloads nothing reads ([`07e0793`](https://github.com/gfriloux/rompom/commit/07e07937cb48323cc67309115ab58025f27ac975))

### Documentation

- Record what v0.20.0 closed, and warn against the m.url "cleanup" ([`d56cada`](https://github.com/gfriloux/rompom/commit/d56cadab735ae979c2c4b3e973adc512a993f607))

### Miscellaneous

- **plans**: Plan v0.20.0 — download progress, and a credential leak found on the way ([`6f133e8`](https://github.com/gfriloux/rompom/commit/6f133e89281dca85721db70dce70ed7ba4163889))

### Dependencies

- **deps**: Bump internetarchive to v0.3.0 and screenscraper to v0.8.0 ([`f792fe3`](https://github.com/gfriloux/rompom/commit/f792fe3d6615777111841881a15163340ea9fbfd))

## [0.19.0] — 2026-08-11

### Features

- **ui**: Fall back to 16 colors without truecolor ([`2705bb8`](https://github.com/gfriloux/rompom/commit/2705bb80190746a7e0769d8bc0e5a21b0c78585d))
- **ui**: Show the end-of-run report inside the interface ([`be86350`](https://github.com/gfriloux/rompom/commit/be863503bc143535586df8bb0b1c138d973e2da5))
- **ui**: Fold the grid below 100 columns ([`08ccc5a`](https://github.com/gfriloux/rompom/commit/08ccc5a624a4811d0444f10f81f1906590f4c8d2))
- **ui**: Align the identification modal on the grid columns ([`fad0d73`](https://github.com/gfriloux/rompom/commit/fad0d73e8e35a73d67d6d51e7de8b493a5fb1b65))
- **ui**: Filter the grid on ROMs awaiting identification ([`073f476`](https://github.com/gfriloux/rompom/commit/073f476ad90e20ac4485d2d9eb77801d30f18f5e))
- **ui**: Write <system>.errors.log from the errors view ([`3af319c`](https://github.com/gfriloux/rompom/commit/3af319c13bbf59e1a2a314cc505cbadd5b66743e))
- **ui**: Filter the grid on failed ROMs ([`ebb0614`](https://github.com/gfriloux/rompom/commit/ebb0614236ed2d3a8aede72f44aa316f47377e2f))
- **ui**: Show run throughput, volume and ETA ([`c03fac1`](https://github.com/gfriloux/rompom/commit/c03fac1eae40fe09cd37a9b3ab2c7d21dfa942df))
- **ui**: Unfold the selected ROM's details ([`63b7ef9`](https://github.com/gfriloux/rompom/commit/63b7ef93f1c06b8b4f8db9426aabd7d36281501c))
- **ui**: Show one line per ROM in arrival order ([`b93dee0`](https://github.com/gfriloux/rompom/commit/b93dee038f9edcf42f46d4630924e3fe36446d4a))

### Refactoring

- **pipeline**: Let the render thread serialise identification modals ([`a240f1d`](https://github.com/gfriloux/rompom/commit/a240f1dcd0bc35701a94be9f774a3953033d5f31))

### Documentation

- Record what v0.19.0 closed in the roadmap ([`8aee437`](https://github.com/gfriloux/rompom/commit/8aee437c9213ac2e40b2e088f20f2fca07e68052))
- Hand off download progress reporting to internetarchive and screenscraper ([`857dcfc`](https://github.com/gfriloux/rompom/commit/857dcfc0a350d39ba7103b243cd408e13d2195c4))

### Miscellaneous

- **plans**: Record the v0.19.0 checks that were actually run ([`7b3c7ea`](https://github.com/gfriloux/rompom/commit/7b3c7eae3f1710f0a144af40d85a73b8b93e0f93))
- **plans**: Plan v0.19.0 — the "turn 4" TUI rewrite ([`2aa4c0c`](https://github.com/gfriloux/rompom/commit/2aa4c0cc52f02b57b60eb28d7d5846f01ba5f6cb))

## [0.18.0] — 2026-08-10

### Features

- **pipeline**: Fail unidentified ROMs instead of blocking without a terminal ([`504984b`](https://github.com/gfriloux/rompom/commit/504984b75bc97a5b7ec8ab9ef6d36b016089ce1e))
- **ui**: Add a non-interactive --plain mode ([`84bcdca`](https://github.com/gfriloux/rompom/commit/84bcdcaf27ab07fd56ef3724e59331b0df0fce32))
- **cli**: Answer the resume prompt up front with --resume ([`a4912fa`](https://github.com/gfriloux/rompom/commit/a4912fa12e7ed0a75f52033e24c40dc38c6c64de))
- **ui**: Add --ascii for terminals without a Nerd Font ([`809b269`](https://github.com/gfriloux/rompom/commit/809b269f90180371a9ba1effbb0882b42319052d))
- **ui**: Show the retry attempt on the bar ([`f00cb6e`](https://github.com/gfriloux/rompom/commit/f00cb6eaaae98e0935512158620cf3b57cd71bea))
- **cli**: Write a starter configuration with --init ([`51a5f94`](https://github.com/gfriloux/rompom/commit/51a5f9477a86d2bc61ce47a9a2116ccc3e246fb3))
- **cli**: Add --list-systems ([`1293a0c`](https://github.com/gfriloux/rompom/commit/1293a0c194cac5b09b2d94fa91a42baf0ed103ba))
- **cli**: Add --version ([`14ea004`](https://github.com/gfriloux/rompom/commit/14ea004558ce8c3662ffa99d58e85b8fbc6b8f1b))

### Bug fixes

- **conf**: Reject a language code ScreenScraper does not serve ([`b46a01f`](https://github.com/gfriloux/rompom/commit/b46a01f931d2349d9863b6b64559a57a6dafdaa7))
- **cli**: Exit non-zero when the system is unknown or has no source ([`95893ee`](https://github.com/gfriloux/rompom/commit/95893ee1cd2d8680132d77147de863f08fba0b59))
- **cli**: Report an unknown argument instead of panicking ([`5401677`](https://github.com/gfriloux/rompom/commit/54016779c785de415e5782ed45b64fac411077a9))
- **collect**: Stop reading the (CD32) platform tag as disc 32 ([`67028a0`](https://github.com/gfriloux/rompom/commit/67028a0210b8125ed59551c40c9b0d009fd2e22f))
- **collect**: Refuse to group two files claiming the same disc number ([`34c3e37`](https://github.com/gfriloux/rompom/commit/34c3e37634bfd6fb435608c5ffceb7eb96614a1f))
- **collect**: Keep what follows a disc indicator in the group name ([`68c1ed4`](https://github.com/gfriloux/rompom/commit/68c1ed4f7a89a87cc23d9d759d2f2af44010c8aa))

### Refactoring

- **collect**: Move multi-disc grouping out of main.rs ([`efcc18b`](https://github.com/gfriloux/rompom/commit/efcc18bb4a5f8209a23820b2490f67ea083ef2ae))
- **pipeline**: Hash with the RustCrypto crates instead of checksums ([`9b77fdd`](https://github.com/gfriloux/rompom/commit/9b77fddd4c27251c04bf2a87c4f65dafaf9a71c4))

### Documentation

- Record what v0.18.0 closed in the roadmap ([`77f85bb`](https://github.com/gfriloux/rompom/commit/77f85bb0c78fd1acaabdf6ba6330ad5525f65c12))
- **ui**: Commit the turn-4 TUI design handoff ([`ab68c67`](https://github.com/gfriloux/rompom/commit/ab68c670847f0ee80379f673424e4bc53d925776))
- Document the Nerd Font requirement and the files rompom writes ([`2c4fe12`](https://github.com/gfriloux/rompom/commit/2c4fe12eb88c2b8c319506a0e866178a3f0e5f1a))
- Correct the test-debt statements left over from v0.16 ([`3da342f`](https://github.com/gfriloux/rompom/commit/3da342f0d4d22a14d6b945639258dd655e6b9540))

### Tests

- **package**: Cover apply_game_path and read_pkgver ([`eb33776`](https://github.com/gfriloux/rompom/commit/eb33776f0a2cf847cb9633638da431a23541c773))
- **pipeline**: Cover search_name and media change detection ([`02245fd`](https://github.com/gfriloux/rompom/commit/02245fdbb9a0a23000743d75e02f697330001e96))
- **collect**: Cover disc detection and multi-disc grouping ([`5237649`](https://github.com/gfriloux/rompom/commit/5237649761f19b6ad380e49844105c7092b65bdb))

### Continuous integration

- Group build(deps) with the other dependency changes ([`d3881ab`](https://github.com/gfriloux/rompom/commit/d3881ab22a2e7935a8b47c1e0a1f65e5c4a3fe08))

### Miscellaneous

- **plans**: Record the v0.18.0 checks that were actually run ([`743100c`](https://github.com/gfriloux/rompom/commit/743100c39de1b606f293620d8b34f27d77294897))
- Move the release profile from the Nix package into Cargo.toml ([`30c7ed9`](https://github.com/gfriloux/rompom/commit/30c7ed997e4d35803d7171075d7a29652b4d0ce6))
- **plans**: Plan v0.18.0 — dependency debt, pure-function tests, CLI UX ([`f3f9e8b`](https://github.com/gfriloux/rompom/commit/f3f9e8baac76d005c981213dcccfd7108097c9dc))

### Dependencies

- **deps**: Stop ignoring RUSTSEC-2022-0004, the crate is gone ([`f121681`](https://github.com/gfriloux/rompom/commit/f121681dec5cfb7a44f21f642e282ccd65b330de))
- **deps**: Drop serde_derive, redundant with serde's derive feature ([`d5766c3`](https://github.com/gfriloux/rompom/commit/d5766c301838ace94ba587c764ec793b2e37091e))
- **deps**: Pin every dependency to the version already locked ([`c35323a`](https://github.com/gfriloux/rompom/commit/c35323a8ab878c4ab0baf6d28893a20b9f819890))

## [0.17.0] — 2026-08-10

### Features

- **ui**: Show why a ROM failed, in the panel and in the summary ([`9366433`](https://github.com/gfriloux/rompom/commit/93664337517275dbbc5d15e96f99c75107bfbfc4))
- **modal**: Tell a wrong game ID from a network failure ([`4e0558a`](https://github.com/gfriloux/rompom/commit/4e0558ad20f1c4b79036e0c9d04ed09f39d4545c))

### Bug fixes

- **state**: Survive a crash without losing the run's state ([`b0a2571`](https://github.com/gfriloux/rompom/commit/b0a25712af25e2cf96364bc3550badd0d35eaf85))
- **package**: Write the OpenBOR launcher into the ROM directory ([`96e6130`](https://github.com/gfriloux/rompom/commit/96e6130ae898a3cc893107c1df23beb8db1964e4))
- **conf**: Name the file and the line when the configuration is unreadable ([`f8b0bfe`](https://github.com/gfriloux/rompom/commit/f8b0bfe2e5a6472e14bfba01d03ba898d6874ddb))
- **main**: Stop printing ScreenScraper credentials on a failed connection ([`f27ab41`](https://github.com/gfriloux/rompom/commit/f27ab414bae9100f36bd13d943baf49b4beb040e))
- **discovery**: Stop treating a ScreenScraper outage as an unknown game ([`18280c2`](https://github.com/gfriloux/rompom/commit/18280c26f37e9fee99a46d9e0dbb24fef267b2cf))

### Refactoring

- **worker**: Type step failures instead of string sentinels ([`fb5683a`](https://github.com/gfriloux/rompom/commit/fb5683a329e64adefa90dcbb1238f0fb82c8bd48))

### Miscellaneous

- **plans**: Record the v0.17.0 checks that were actually run ([`fe7c8cd`](https://github.com/gfriloux/rompom/commit/fe7c8cd6f9fb334e508a2a64854a045a860ea490))
- **plans**: Record what P1.1 turned up ([`e66e6b9`](https://github.com/gfriloux/rompom/commit/e66e6b9164e3c2a5d37bf988b6f4ee01b82db8d8))
- **plans**: Retire the root plans and open the v0.17.0 plan ([`bb1f64c`](https://github.com/gfriloux/rompom/commit/bb1f64c34a43778dab9903bbd2076efb0a47c0dc))

### Dependencies

- **deps**: Bump screenscraper to v0.7.0 ([`b925e01`](https://github.com/gfriloux/rompom/commit/b925e011f7e73ae563892b95364a396e16f9a21d))

## [0.16.0] — 2026-08-09

### Bug fixes

- **package**: Fall back to the epoch on a malformed ScreenScraper date ([`72f6d5e`](https://github.com/gfriloux/rompom/commit/72f6d5e0e26d8a96c8511ecba6de4a5c381890a0))
- **collect**: Report collection failures instead of panicking under the TUI ([`aa5853a`](https://github.com/gfriloux/rompom/commit/aa5853a57401cb3f8abf98f884803eef9f0b0d3e))
- **state**: Restart an unfinished ROM instead of resuming it mid-pipeline ([`2b4010d`](https://github.com/gfriloux/rompom/commit/2b4010d76d65d1a466d81e7129f4952ea23ebe0d))
- **pipeline**: Stop dispatching successors after a definitive failure ([`fa55cbf`](https://github.com/gfriloux/rompom/commit/fa55cbfe7fd80713c099feb5ac818c962801bb36))
- **pipeline**: Turn a handler panic into a failed step instead of a deadlock ([`2449c4a`](https://github.com/gfriloux/rompom/commit/2449c4ae890158e80fb347afaaf28c74c117cde7))
- **pipeline**: Reject path separators in media filenames ([`ea649a7`](https://github.com/gfriloux/rompom/commit/ea649a7140e85f2f459d5530ff666cce9c6bd573))
- **package**: Escape every ScreenScraper field injected into a PKGBUILD ([`8aa9ff2`](https://github.com/gfriloux/rompom/commit/8aa9ff21e663f895aef28286da43edd0606e2c6e))
- **deps**: Upgrade quick-xml to 0.41 (RUSTSEC-2026-0194/0195) ([`dcfa1d6`](https://github.com/gfriloux/rompom/commit/dcfa1d693ead1673a26498b52a5412140b96b82c))
- **nix**: Align the rompom package version with Cargo.toml ([`b907097`](https://github.com/gfriloux/rompom/commit/b907097e9f58408df2591d1b4e4fab6fdc7143b7))

### Documentation

- Close the P0 lot and record what the diagnosis missed ([`34de4cb`](https://github.com/gfriloux/rompom/commit/34de4cb3b2748621ab7e12863aaba7e45c0cb7b9))
- Record the whitelist arbitration in the v0.16.0 plan ([`833ce5e`](https://github.com/gfriloux/rompom/commit/833ce5e594275c0b47661b245945abf139b9e2f0))
- Land a regression test with its fix instead of as a red commit ([`812b427`](https://github.com/gfriloux/rompom/commit/812b4279b0075410cfeb24e29d7187cfba0cd029))
- Add the v0.16.0 plan for the failure-path lot ([`2a4515d`](https://github.com/gfriloux/rompom/commit/2a4515d3063b81b210333b9f5a733555bb44a8b4))
- Record the dependency-security debt in the roadmap ([`509d935`](https://github.com/gfriloux/rompom/commit/509d935d27f4407c68824cbd535e8ca7fb18c2b3))
- Add PROCEDURE_PLANS.md defining the working norms ([`eb5ac98`](https://github.com/gfriloux/rompom/commit/eb5ac9874cbf445bbb5312258dea885283aabd4a))

### Tests

- **package**: Pin the description.xml output with a snapshot ([`0576bc2`](https://github.com/gfriloux/rompom/commit/0576bc20c439e6eedbb9c32cdffec8e548c92984))

### Continuous integration

- Allowlist the advisories that cannot be fixed from this repository ([`5028584`](https://github.com/gfriloux/rompom/commit/5028584206ebdd906849cc74d5523e5091e286f9))
- Enable Renovate for dependency updates ([`a61c2ce`](https://github.com/gfriloux/rompom/commit/a61c2ce4f3b4f88a8489aa3b2f412d9c91a7f773))
- Add GitHub Actions workflows for CI and release ([`d39a4ce`](https://github.com/gfriloux/rompom/commit/d39a4ce5530f557d62d95947c38e2dc643acc3ba))
- Generate CHANGELOG.md from the Conventional Commits ([`562ad29`](https://github.com/gfriloux/rompom/commit/562ad297da5a411762d9653b7120f4b2b45c8316))
- Add a Justfile as the single definition of the quality gates ([`cf75a23`](https://github.com/gfriloux/rompom/commit/cf75a23a432f5756819bac6cce25bc984cfc6cd1))

### Miscellaneous

- **nix**: Add git-cliff and cargo-audit to the dev shell ([`cfac737`](https://github.com/gfriloux/rompom/commit/cfac73775309b064e093cb0d76ec876e5f6a82fb))

### Dependencies

- **deps**: Update Rust crate openssl to v0.10.80 [SECURITY] (#19) ([`fa9c379`](https://github.com/gfriloux/rompom/commit/fa9c3798c8d56800b8dfdd06288921752cb76856))
- **deps**: Update Rust crate chrono to v0.4.45 (#20) ([`63988d6`](https://github.com/gfriloux/rompom/commit/63988d669e4a74ae0b92193848b94d0bda1c5284))

## [0.15.0] — 2026-04-26

### Features

- **all**: Add support for multi-disk systems ([`af89fe9`](https://github.com/gfriloux/rompom/commit/af89fe987dc61dc067194e862b00b66566cd8590))

### Documentation

- **all**: Rework readme ([`08d24ca`](https://github.com/gfriloux/rompom/commit/08d24cabfca3945d755d40dc2b714d3c8d6176e4))

## [0.14.2] — 2026-04-25

### Bug fixes

- **all**: Fix cancel/resume of rompom ([`efd7300`](https://github.com/gfriloux/rompom/commit/efd7300ec8d1df1f51e313e3081008299de8f31d))

## [0.14.1] — 2026-04-25

### Refactoring

- **all**: Split large modules into focused sub-modules ([`8733b56`](https://github.com/gfriloux/rompom/commit/8733b560bdeda8f32d2fb6114e648c2eceedeb4b))

### Dependencies

- **all**: Update Cargo.lock ([`7e8af35`](https://github.com/gfriloux/rompom/commit/7e8af35f5b27de24e5345a7d0870b4d2bcc386ea))

## [0.14.0] — 2026-04-25

### Features

- **ui**: Media coverage should count unchanged medias ([`d45eb74`](https://github.com/gfriloux/rompom/commit/d45eb74675e68dce426f9809b22dbf538ea3bdcc))
- **ui**: Track description.xml changes with icon and pkgver bump ([`12aec61`](https://github.com/gfriloux/rompom/commit/12aec61fc7605419953abbfb4812fa575fadaa6b))
- **all**: Add --debug flag to log per-ROM pipeline decisions ([`e364ea7`](https://github.com/gfriloux/rompom/commit/e364ea79d94c4f3606d5429598ef904bc688990b))
- **ui**: Distinguish downloaded vs unchanged media icons ([`00bbd9d`](https://github.com/gfriloux/rompom/commit/00bbd9d57c6727dfa50fab02e3f5da90a4c0635e))
- **all**: Refactor pipeline to DAG-based task queue with state machines (#18) ([`0564682`](https://github.com/gfriloux/rompom/commit/05646820f7bbde9284dc314e9ab74c9c06cabaab))
- **all**: Add package + home-manager module ([`00cc220`](https://github.com/gfriloux/rompom/commit/00cc2207b00185df3a494fd1c869ab113a45db67))

### Bug fixes

- **all**: Strip ROM extension from normalized pkgname ([`b53acc6`](https://github.com/gfriloux/rompom/commit/b53acc6f6bbd5436a1873e8c5b6e9747c198e243))

### Miscellaneous

- **nix**: Set rompom as default package ([`c0ea50a`](https://github.com/gfriloux/rompom/commit/c0ea50ae55093e1fcbd131aff973ef89fc7c9d2a))

### Dependencies

- **all**: Update Cargo.lock ([`8c223d1`](https://github.com/gfriloux/rompom/commit/8c223d1e3f8e9261f220a5a65f1834474bad7353))
- **all**: Cargo update ([`a03e13e`](https://github.com/gfriloux/rompom/commit/a03e13ebef431e32f5cc1a53821427ffd83ba944))

## [0.13.0] — 2026-04-19

### Features

- **all**: Feat: skip SHA1 computation using mtime+size fast-path for folder ROMs ([`c4fec03`](https://github.com/gfriloux/rompom/commit/c4fec03317cb75c135ca2811860e1e60bf025ed8))
- **all**: Add incremental update support with state tracking ([`a5630d5`](https://github.com/gfriloux/rompom/commit/a5630d5d10bd70ceec38b66f87bf9f19f3e5e8a7))

## [0.12.0] — 2026-04-19

### Features

- **all**: Allows to search for a game or identify ROM by it's SS ID ([`374b0b0`](https://github.com/gfriloux/rompom/commit/374b0b001499f8452827fc9e17619c1408418fe2))

## [0.11.0] — 2026-04-19

### Features

- **all**: Work with folders too ([`235b6c0`](https://github.com/gfriloux/rompom/commit/235b6c0756e1be5384d81560386df2a1585c83e8))
- **all**: Change ROM sources, config needs to be updated ([`2e6cedf`](https://github.com/gfriloux/rompom/commit/2e6cedfc07448037554fbf28db56e289f5f04363))

### Documentation

- **all**: Update for v0.11.0 ([`1d3070a`](https://github.com/gfriloux/rompom/commit/1d3070a03e5766e9da93daf31e2c8722ffbcfe62))

## [0.10.0] — 2026-04-19

### Features

- **all**: Add bottom line on completed pannel to print media legend ([`8d1e56b`](https://github.com/gfriloux/rompom/commit/8d1e56bc581f6b22f7b0d2ff30efff69b974d740))
- **all**: Use real xml lib to create description.xml ([`54c5702`](https://github.com/gfriloux/rompom/commit/54c5702dbc73a5080023ed1dd42fde482cef1fda))
- **all**: Use template to create OpenBOR launcher ([`9943889`](https://github.com/gfriloux/rompom/commit/9943889520ee6ef2d6de31c89aa7022dbb902581))
- **all**: Whole PKGBUILD is now created from template ([`6d22b55`](https://github.com/gfriloux/rompom/commit/6d22b559e8d8dbb9af3c318d2c868a6b72962cf1))
- **all**: Use templates to make it easier to maintain code ([`d0dc3d2`](https://github.com/gfriloux/rompom/commit/d0dc3d22de929e29c01d4bdacfcdd1e43954fca9))
- **all**: Change how we manage languages ([`8ffd5b4`](https://github.com/gfriloux/rompom/commit/8ffd5b403b4940de615b5755190efb59e75d25fb))

### Refactoring

- **all**: Naming convention ([`38c3f2a`](https://github.com/gfriloux/rompom/commit/38c3f2aed52bee518551d1f7c1d08be3e6a8d5cd))
- **all**: Simplify pkgbuild logic ([`d884126`](https://github.com/gfriloux/rompom/commit/d8841266302a5d83c64861538b5add6ca69c9b07))

### Documentation

- **all**: Update ([`c8cb234`](https://github.com/gfriloux/rompom/commit/c8cb2342784f180dc7ffaa07f6db48ddc926312e))
- **all**: Update changes on v0.10.0 ([`c839ace`](https://github.com/gfriloux/rompom/commit/c839ace44c4a7ef7d6198702db1f9af9067e5b80))

## [0.9.0] — 2026-04-18

### Features

- **all**: Add stats on how scraping went ([`94936b3`](https://github.com/gfriloux/rompom/commit/94936b3935e652a8e061397d5334d7d31f3f98e2))

### Documentation

- **all**: Update ([`0a5e854`](https://github.com/gfriloux/rompom/commit/0a5e854a2e75f792a3bf860618d07ef97f143d1c))

## [0.8.1] — 2026-04-18

### Features

- **all**: Remove the packaging pannel ([`77089ad`](https://github.com/gfriloux/rompom/commit/77089adafaa0c5a8ea6b4ddd14f867ba59b684a3))

### Documentation

- **all**: Update ([`1bb64ea`](https://github.com/gfriloux/rompom/commit/1bb64eac5be87ee16683fedc8ca27b864765d982))

## [0.8.0] — 2026-04-18

### Features

- **ui**: Enhance it. add progress bars ([`945e782`](https://github.com/gfriloux/rompom/commit/945e7825254d60e64eca8c5f6a60ca21dabd6015))
- **all**: Use ratatui for UI ([`4d065f8`](https://github.com/gfriloux/rompom/commit/4d065f8fa3c6be74014b78d2bc88adb0b8fb9603))
- **all**: Run stages in parallel! ([`2ac9a35`](https://github.com/gfriloux/rompom/commit/2ac9a35b0da25e484f9de0a3fd309879757a4d16))

### Documentation

- **all**: Update ([`1636bf8`](https://github.com/gfriloux/rompom/commit/1636bf87d242bafd6d08cab9ce7bf7e9481f9d10))

## [0.6.0] — 2026-04-18

### Features

- **all**: Enhance code inside main.rs ([`a438691`](https://github.com/gfriloux/rompom/commit/a43869107a7e6c2bfe82b67e16c810be57b4d3e9))
- **all**: Rompom will now support downloading of medias ([`3260a91`](https://github.com/gfriloux/rompom/commit/3260a91227c44fa6ee8fb9fc5a4f30ff1e706554))
- **all**: Have an UI! ([`49af833`](https://github.com/gfriloux/rompom/commit/49af833f2a116466801d50e3db87f45f0a2e4cce))
- **all**: Use latest version of screenscraper and internetarchive ([`7d0f224`](https://github.com/gfriloux/rompom/commit/7d0f22430fcb1aa187339f2b3348d83efc4b07a0))

### Bug fixes

- **all**: Don't panic if ia_items doesn't exist ([`23d1aa4`](https://github.com/gfriloux/rompom/commit/23d1aa4e90656072f5847df5b17f8475db122ea9))

### Refactoring

- **all**: Better code overall ([`299c60c`](https://github.com/gfriloux/rompom/commit/299c60cbe830e5c2ce98a48f3f6f9b1bf2074de3))
- **all**: Enhance code in emulationstation.rs ([`d432f98`](https://github.com/gfriloux/rompom/commit/d432f98c309a46df25ce44c0e39a381bd4610acc))
- **all**: Trying to separate things for maintainability ([`d7f30d4`](https://github.com/gfriloux/rompom/commit/d7f30d48788e0af8e48ab7abdfbcee9304428028))

### Documentation

- **all**: First version ([`af79ff2`](https://github.com/gfriloux/rompom/commit/af79ff234ace6aa2dd88c683b8f230378e261cd9))

### Miscellaneous

- **git**: Update ([`4519134`](https://github.com/gfriloux/rompom/commit/4519134ab662295af9e2cda64f1e7292163debbe))
- **git**: Add .gitignore ([`5d061bf`](https://github.com/gfriloux/rompom/commit/5d061bffd4e9052d8deac7ba8b86603ecc9d4a9a))
- **nix**: First version ([`67c91d9`](https://github.com/gfriloux/rompom/commit/67c91d9ba05cf46c43f101c5dad1ad7a8c702410))

## [0.0.2] — 2020-10-01

<!-- generated by git-cliff -->
