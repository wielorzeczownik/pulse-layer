# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0](https://github.com/wielorzeczownik/pulse-layer/compare/v0.4.1...v0.5.0) - 2026-12-08

### Features

- Refresh app and overlay styling, add transparent overlay background (#414) ([50194df](https://github.com/wielorzeczownik/pulse-layer/commit/50194df7801eb1b6aad8f5a6fb60a3394586d1ac))

### Bug Fixes

- Pre-seed AppRun with 0755 so appimagetool accepts it ([37e15b1](https://github.com/wielorzeczownik/pulse-layer/commit/37e15b1867c92e810182f6426177fd2aa6fc29c3))

### CI/CD

- Update dependency prettier to v3.10.2 (#408) ([c0bde6a](https://github.com/wielorzeczownik/pulse-layer/commit/c0bde6ac2dab2297ebc42d6f8269e7313b6acc2a))
- Update taiki-e/install-action action to v2.90.11 (#409) ([bb6490e](https://github.com/wielorzeczownik/pulse-layer/commit/bb6490ecccf8ac422208e2d8157cb98c983bfb13))
- Update davidanson/markdownlint-cli2-action action to v25.1.0 (#411) ([aad081e](https://github.com/wielorzeczownik/pulse-layer/commit/aad081eacd646d2b0a007e9a757f8e19a9f8c840))
- Update anchore/sbom-action action to v0.24.4 (#407) ([8661fa4](https://github.com/wielorzeczownik/pulse-layer/commit/8661fa4aec5b0a18233d56fbbd9475a5bbf3c9ac))

### Dependencies

- Update dependency eslint to v10.16.0 (#410) ([f80feb5](https://github.com/wielorzeczownik/pulse-layer/commit/f80feb51ced764cbe026cf1ee6ac0be6de42a1cb))
- Update dependency vite to v8.4.1 (#406) ([c4d827b](https://github.com/wielorzeczownik/pulse-layer/commit/c4d827b5bebf178adde1cf5d56e2774b42b30197))
- Update dependency stylelint-config-recess-order to v7.10.2 (#405) ([d251ba4](https://github.com/wielorzeczownik/pulse-layer/commit/d251ba476864a3d2294baa67a684107e66b4e84a))

## [0.4.1](https://github.com/wielorzeczownik/pulse-layer/compare/v0.4.0...v0.4.1) - 2026-12-08

### Security

- Update rust crate serde_json to v1.0.157 [security] (#412) ([76d444e](https://github.com/wielorzeczownik/pulse-layer/commit/76d444e8e259a2fe6b8489cc41e5422c1e2cf757))

### Documentation

- Link tech badges to their homepages ([cb918dc](https://github.com/wielorzeczownik/pulse-layer/commit/cb918dc589c0793b349e3fd428781dfd4ac36cab))
- Move logo above title and tidy badges ([5dacd26](https://github.com/wielorzeczownik/pulse-layer/commit/5dacd2680a3c8e38fc0f9fcb42601c824e628757))

### CI/CD

- Run label and assign on pull_request now that pull_request_target is blocked (#413) ([886e6e9](https://github.com/wielorzeczownik/pulse-layer/commit/886e6e9c0b5be485f9289d069cd10208d096213a))
- Update dtolnay/rust-toolchain digest to 3900882 (#386) ([8202919](https://github.com/wielorzeczownik/pulse-layer/commit/8202919cd13acf2bc6584db53013ab2f2c0a47bb))
- Update taiki-e/install-action action to v2.90.8 (#400) ([d9d459e](https://github.com/wielorzeczownik/pulse-layer/commit/d9d459e5a5cdf553bbd3e246ae521b6c5bd7d605))

### Dependencies

- Update dependency eslint-config-prettier to v10.1.9 (#404) ([803cc8e](https://github.com/wielorzeczownik/pulse-layer/commit/803cc8ed3a2e1227c2394b15f40b39eab6dd6ebc))
- Update html-eslint monorepo to v0.69.0 (#403) ([2ea36e9](https://github.com/wielorzeczownik/pulse-layer/commit/2ea36e96687cb6578cd2dbad02b94a46a7322e29))
- Update dependency vite to v8.4.0 (#402) ([0ed2243](https://github.com/wielorzeczownik/pulse-layer/commit/0ed22437331df7184919aa88161b9cd71fb25f68))
- Update dependency typescript-eslint to v8.74.0 (#401) ([7f36133](https://github.com/wielorzeczownik/pulse-layer/commit/7f36133682f46a1d4645be39eb0bc51eaf296a0f))
- Update rust crate anyhow to v1.0.105 (#399) ([85e5dc3](https://github.com/wielorzeczownik/pulse-layer/commit/85e5dc303501fe1c1a9e091068e57a838f619b2c))
- Update dependency vitest to v5.1.2 (#398) ([c537c45](https://github.com/wielorzeczownik/pulse-layer/commit/c537c45c30f558da3a7fe5593b06e07188181fb3))
- Update dependency eslint-plugin-sonarjs to v4.2.3 (#397) ([176bdec](https://github.com/wielorzeczownik/pulse-layer/commit/176bdec1bb9328129b4787b73d98dd4333b2bfc1))
- Update dependency @types/node to v26.6.11 (#396) ([b5c696d](https://github.com/wielorzeczownik/pulse-layer/commit/b5c696d00017e1abc0af82054b307f9e733abe97))
- Update dependency typescript-eslint to v8.73.0 (#392) ([a154d77](https://github.com/wielorzeczownik/pulse-layer/commit/a154d77af6e0d636f9df2f0cc642e4dbd63589d2))

## [0.4.0](https://github.com/wielorzeczownik/pulse-layer/compare/v0.3.3...v0.4.0) - 2026-11-23

### Features

- Replace logo with smart ring icon (#393) ([a5ed934](https://github.com/wielorzeczownik/pulse-layer/commit/a5ed93439c507e6dcdd8dfaa91050eb039e83f19))
- Self-update from signed GitHub releases (#384) ([9ec98eb](https://github.com/wielorzeczownik/pulse-layer/commit/9ec98ebd78d674f4b6c89772b1cd0f8d3923d894))

### Performance

- Compress app icon images (#394) ([dbeab20](https://github.com/wielorzeczownik/pulse-layer/commit/dbeab203a2320d78ce111656ebc85f9c43fd7242))

### Documentation

- Make contributing, security and issue forms friendlier (#395) ([729dbaf](https://github.com/wielorzeczownik/pulse-layer/commit/729dbaf81ed1e41bdc56556538dca0fb1453157d))
- Rewrite readme, use the svg icon and redo overlay previews (#383) ([a387833](https://github.com/wielorzeczownik/pulse-layer/commit/a387833897119f42eb18b6ee598798a62a9c1171))

### CI/CD

- Update taiki-e/install-action action to v2.90.5 (#390) ([56b7d27](https://github.com/wielorzeczownik/pulse-layer/commit/56b7d272be7465b936bf3131709d82c4671c404e))
- Update taiki-e/install-action action to v2.90.3 (#382) ([63dbf0e](https://github.com/wielorzeczownik/pulse-layer/commit/63dbf0e01856b495abcdd54bfef40268d2ecfb09))
- Update dependency prettier to v3.10.1 (#381) ([e79c50c](https://github.com/wielorzeczownik/pulse-layer/commit/e79c50c507ff2d21428fa7ba03e23424350a69f0))
- Update softprops/action-gh-release action to v3.0.4 (#379) ([63264c7](https://github.com/wielorzeczownik/pulse-layer/commit/63264c773e6a0f5d05ccb64309349906e2f6d956))

### Dependencies

- Update dependency eslint to v10.15.0 (#391) ([d6dc421](https://github.com/wielorzeczownik/pulse-layer/commit/d6dc4210f13580e96cce65089358c657a3bec0e8))
- Update rust crate uuid to v1.29.3 (#389) ([0f87bcc](https://github.com/wielorzeczownik/pulse-layer/commit/0f87bcc29b58895dd12bbd1de3072ae243990804))
- Update dependency vitest to v5.1.1 (#388) ([228848d](https://github.com/wielorzeczownik/pulse-layer/commit/228848d25096f40c501a088ec2817da11a1fdc5b))
- Update dependency stylelint-config-recess-order to v7.10.1 (#387) ([b6cc317](https://github.com/wielorzeczownik/pulse-layer/commit/b6cc3175ad8a242e2e5cb7a61b8d8be86a930250))
- Update html-eslint monorepo to v0.68.0 (#380) ([e50a8e2](https://github.com/wielorzeczownik/pulse-layer/commit/e50a8e26c9e7b18a3b0c98f55f50b7b81dd44177))
- Update rust crate uuid to v1.29.2 (#378) ([83b1308](https://github.com/wielorzeczownik/pulse-layer/commit/83b130846fa695217ec60cdf77008375c70dec3f))

### Miscellaneous

- Optimize icon svg with svgo (#385) ([656d9eb](https://github.com/wielorzeczownik/pulse-layer/commit/656d9ebe0e6f535b279a6a9fe4ec3e3a0be30d0c))

## [0.3.3](https://github.com/wielorzeczownik/pulse-layer/compare/v0.3.2...v0.3.3) - 2026-11-16

### Build System

- Drop autoprefixer ([7c5d4e0](https://github.com/wielorzeczownik/pulse-layer/commit/7c5d4e0fc47ccda8b1e891b6557797245e8484d9))

### CI/CD

- Update taiki-e/install-action action to v2.89.1 (#372) ([3301099](https://github.com/wielorzeczownik/pulse-layer/commit/3301099f692434170fadb49de351151ca6064c62))
- Create lightweight tags ([a2eaf48](https://github.com/wielorzeczownik/pulse-layer/commit/a2eaf48ad3e565a90ac6359f8b07da3034bd865f))
- Update swatinem/rust-cache action to v2.9.3 (#362) ([5083e82](https://github.com/wielorzeczownik/pulse-layer/commit/5083e82dda6742b3fbd158e7d35f345cc51d3fa2))
- Update taiki-e/install-action action to v2.87.31 (#363) ([89618ea](https://github.com/wielorzeczownik/pulse-layer/commit/89618ead0d4b006cc6630a761fc9f94ac02d8a42))
- Update pozil/auto-assign-issue action to v4.1.0 (#364) ([2e4d4ac](https://github.com/wielorzeczownik/pulse-layer/commit/2e4d4ac85e42a089bc33f561f3f8f061f7be28ea))
- Update davidanson/markdownlint-cli2-action action to v25 (#366) ([5b21aca](https://github.com/wielorzeczownik/pulse-layer/commit/5b21aca377a07b11f32bb25c4845f2a925cb4e1c))
- Update taiki-e/install-action action to v2.87.29 (#352) ([3d86c9c](https://github.com/wielorzeczownik/pulse-layer/commit/3d86c9ce9b5cc3fc686d4493ace65f39311fc1c4))

### Dependencies

- Update dependency vite to v8.3.8 (#377) ([b8ce12f](https://github.com/wielorzeczownik/pulse-layer/commit/b8ce12f0df59a151e617795ba121b6ccf38ffb43))
- Update dependency typescript-eslint to v8.72.2 (#376) ([e47e8e8](https://github.com/wielorzeczownik/pulse-layer/commit/e47e8e86488d5d5c111d18d6594302753f7f54e3))
- Update rust crate uuid to v1.29.1 (#371) ([5b9ec47](https://github.com/wielorzeczownik/pulse-layer/commit/5b9ec47747852b2790e970219a096c82ea4dccd9))
- Lock file maintenance (#375) ([16a73f5](https://github.com/wielorzeczownik/pulse-layer/commit/16a73f5a541250bba59d21c500344fa3f3ba298c))
- Update dependency vitest to v5.1.0 (#370) ([b1f5c24](https://github.com/wielorzeczownik/pulse-layer/commit/b1f5c24076df4a72ce99c3b440a7635c228ef3a8))
- Update dependency stylelint-config-recess-order to v7.10.0 (#369) ([1bf522f](https://github.com/wielorzeczownik/pulse-layer/commit/1bf522ffb77566509ceb2c1055db4c481d19e7c2))
- Update dependency eslint to v10.14.0 (#368) ([b560a3f](https://github.com/wielorzeczownik/pulse-layer/commit/b560a3f821de14cf2f4929592b2e1c3a89389d30))
- Update dependency vite to v8.3.6 (#367) ([a1eb967](https://github.com/wielorzeczownik/pulse-layer/commit/a1eb9673aee73fa0de907a15e479851a84c48143))
- Lock file maintenance (#359) ([b8dfef4](https://github.com/wielorzeczownik/pulse-layer/commit/b8dfef4f997ecbcfbb58f237efa7f2c297e6c68e))
- Update node.js to v26 (#365) ([060b6c0](https://github.com/wielorzeczownik/pulse-layer/commit/060b6c069971fc515dbc38c48472215966b8beb5))
- Update dependency typescript-eslint to v8.72.1 (#361) ([4e4756f](https://github.com/wielorzeczownik/pulse-layer/commit/4e4756f7bd3a87be2832f70464f8bfd7802562ad))
- Update dependency autoprefixer to v10.6.2 (#360) ([5f5f4c1](https://github.com/wielorzeczownik/pulse-layer/commit/5f5f4c1e129882a914e701121a8555c547dbece3))
- Update dependency typescript-eslint to v8.72.0 (#355) ([26fae82](https://github.com/wielorzeczownik/pulse-layer/commit/26fae8260edc014bf88c3e99339d575653887bd2))
- Update rust crate uuid to v1.29.0 (#356) ([469bb06](https://github.com/wielorzeczownik/pulse-layer/commit/469bb064621b0622b6fcd641b84ccfa07f1c5929))
- Update dependency stylelint-config-recess-order to v7.9.0 (#354) ([6847b2e](https://github.com/wielorzeczownik/pulse-layer/commit/6847b2eb564caa5731376ccd304f5609a6297d40))
- Update dependency eslint-plugin-unicorn to v79 (#357) ([395afb4](https://github.com/wielorzeczownik/pulse-layer/commit/395afb4dcc94f839bcf092f41f0997e4596b3778))
- Update dependency eslint to v10.13.0 (#353) ([2952388](https://github.com/wielorzeczownik/pulse-layer/commit/29523885401bd5edf588af725ed1508f7e4d4d21))
- Update dependency vite-plugin-singlefile to v2.3.4 (#351) ([5eb28ea](https://github.com/wielorzeczownik/pulse-layer/commit/5eb28ea727fc863498b10f1c239eddd4af47b5a4))
- Update dependency vite to v8.3.5 (#350) ([fa0c8a3](https://github.com/wielorzeczownik/pulse-layer/commit/fa0c8a3fb403bacf56ac29cc770ab398c6e5655b))

## [0.3.2](https://github.com/wielorzeczownik/pulse-layer/compare/v0.3.1...v0.3.2) - 2026-10-26

### Security

- Update rust crate tokio to v1.54.1 [security] (#345) ([5fefe7a](https://github.com/wielorzeczownik/pulse-layer/commit/5fefe7ac1a3ae55b84bff537d40c9594b666013f))

### Bug Fixes

- Draft releases before uploading assets (#347) ([28fee75](https://github.com/wielorzeczownik/pulse-layer/commit/28fee756d8a4939b8276dba9fc793a430d987537))

### CI/CD

- Update dtolnay/rust-toolchain digest to b725eda (#348) ([630a7d3](https://github.com/wielorzeczownik/pulse-layer/commit/630a7d39c791b9f4f47cb6d101fccbe9047c29b2))
- Cut release candidates on push and stable releases weekly (#346) ([68a7331](https://github.com/wielorzeczownik/pulse-layer/commit/68a7331ba2616c88e0482a45ec25773873a7606f))

### Dependencies

- Update dependency stylelint-config-recess-order to v7.8.2 (#349) ([f6d04ed](https://github.com/wielorzeczownik/pulse-layer/commit/f6d04ed94add806bc8f7e1cb2d680ffae8809b99))

## [0.3.1](https://github.com/wielorzeczownik/pulse-layer/compare/v0.3.0...v0.3.1) - 2026-10-21

### Bug Fixes

- Match breaking changes by field so they get their own section ([3071845](https://github.com/wielorzeczownik/pulse-layer/commit/3071845bdebd9de4e0dbb45fecf8e8f64f35263d))
- Group fix(deps) updates under dependencies ([5c7fcba](https://github.com/wielorzeczownik/pulse-layer/commit/5c7fcbad0c824e5e7ef3151f025a627daa34a301))

### Documentation

- Explain how to verify attestations in release notes ([192b698](https://github.com/wielorzeczownik/pulse-layer/commit/192b69862f072ea0464cd4a098e089cbe55ee5a4))
- Use shared pull request template from .github ([e1202b1](https://github.com/wielorzeczownik/pulse-layer/commit/e1202b1e142c93192f46e24252e318c7875e67d0))
- Use shared code of conduct from .github ([f4b0f2f](https://github.com/wielorzeczownik/pulse-layer/commit/f4b0f2f577a788507d56322c27fd55dd0f4b31fb))

### Build System

- Use built-in manager for workflow tool versions ([f76f502](https://github.com/wielorzeczownik/pulse-layer/commit/f76f5025e668dac4d6baf3a6dfb32c409cf2df74))
- Drop rules covered by shared preset ([983058d](https://github.com/wielorzeczownik/pulse-layer/commit/983058dbbfac9d9dae33af0f31ff7ededdfdde45))
- Extend shared preset from .github ([5533690](https://github.com/wielorzeczownik/pulse-layer/commit/55336902f796ab87b4ea6425d4a628f54348b0c0))
- Open one pull request per dependency (#343) ([5dbbb5a](https://github.com/wielorzeczownik/pulse-layer/commit/5dbbb5a501212e2c4743324d7522f5f840890731))
- Update all non-major (#341) ([b6f1069](https://github.com/wielorzeczownik/pulse-layer/commit/b6f1069da79ebc6302f8af73fd85d896b8974b7b))

### CI/CD

- Attach an spdx sbom to releases ([19872a8](https://github.com/wielorzeczownik/pulse-layer/commit/19872a8c5801a6d7257da4cc96be9381757ddfa6))
- Move pinned tool versions to workflow env ([5c3c3c6](https://github.com/wielorzeczownik/pulse-layer/commit/5c3c3c6f80b87ed2b75f413c3a9f6dfc8d805b63))

### Dependencies

- Lock file maintenance (#342) ([9dc9563](https://github.com/wielorzeczownik/pulse-layer/commit/9dc956317d2b81c02a3b1abc701d9d51222d61cf))

## [0.3.0](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.59...v0.3.0) - 2026-10-18

### Features

- Ship installers for macOS, Windows and Linux (#340) ([d790d6a](https://github.com/wielorzeczownik/pulse-layer/commit/d790d6ac0427a447336518d838e3d134948f1399))

### Documentation

- Add the app icon and show it as the README logo (#339) ([f568155](https://github.com/wielorzeczownik/pulse-layer/commit/f568155ab14331488897de9355b1942c95c13b23))

### CI/CD

- Ship a universal macOS app and skip tool installs on empty runs (#338) ([327dec3](https://github.com/wielorzeczownik/pulse-layer/commit/327dec3e48bce2b6194143304e8edb6d80cc3bf0))
- Hand dependency fixes to renovate (#337) ([30510b0](https://github.com/wielorzeczownik/pulse-layer/commit/30510b06c92833cd6a8cb0c7601be1398385b5a9))
- Merge light checks into one job and render audit reports ([687b1fb](https://github.com/wielorzeczownik/pulse-layer/commit/687b1fb41a5a6f326b1e32ffce18af7651c0ba87))
- Batch updates weekly and skip bot PRs in label/assign ([0415b4d](https://github.com/wielorzeczownik/pulse-layer/commit/0415b4d6b264bbba7e6b33e31d6339352292aa84))
- Update taiki-e/install-action action to v2.87.27 (#335) ([de37f6d](https://github.com/wielorzeczownik/pulse-layer/commit/de37f6de8b8258923da1c56c236a5509b76c2205))

## [0.2.59](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.58...v0.2.59) - 2026-10-17

### Build System

- Update dependency eslint-plugin-unicorn to v78 (#333) ([8b5b26a](https://github.com/wielorzeczownik/pulse-layer/commit/8b5b26ad12b511f2b50a7d2d5e87d5a4fbc60c2f))
- Update dependency typescript-eslint to v8.71.2 (#332) ([1de03cc](https://github.com/wielorzeczownik/pulse-layer/commit/1de03ccd3e393257de793f2292d535685780cf04))
- Update dependency vitest to v5.0.4 (#331) ([63a53fe](https://github.com/wielorzeczownik/pulse-layer/commit/63a53fe1aa348fe526d7bbd360a1facb2e0a2664))

### CI/CD

- Update actions/setup-node action to v7.1.0 (#330) ([a448272](https://github.com/wielorzeczownik/pulse-layer/commit/a448272a9564db33ddf24490ea2fff212574ac74))

### Dependencies

- Update rust crate tokio to v1.53.3 (#334) ([3255447](https://github.com/wielorzeczownik/pulse-layer/commit/325544778a01ebfc1e739b4d4032e74d033abbec))

## [0.2.58](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.57...v0.2.58) - 2026-10-14

### Build System

- Update dependency eslint-plugin-unicorn to v77 (#314) ([b0a3d98](https://github.com/wielorzeczownik/pulse-layer/commit/b0a3d982f872ce5b84438759e7e83a2a9cfbdbae))

### CI/CD

- Update artifact actions (#329) ([a9403ae](https://github.com/wielorzeczownik/pulse-layer/commit/a9403ae4ad10e4841ccdb6c4aea6c030dc037d1d))
- Update taiki-e/install-action action to v2.87.26 (#327) ([f440e99](https://github.com/wielorzeczownik/pulse-layer/commit/f440e99142d086dca8e51ff46bbe4a8542ae98b6))

### Dependencies

- Update rust crate serde_json to v1.0.154 (#328) ([cae1a18](https://github.com/wielorzeczownik/pulse-layer/commit/cae1a182aa9e3eb12b50221c3927fbf842f9d08f))

## [0.2.57](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.56...v0.2.57) - 2026-10-14

### Dependencies

- Update rust crate serde_json to v1.0.152 (#325) ([a41cdd9](https://github.com/wielorzeczownik/pulse-layer/commit/a41cdd9669ccf29316dade4e760396657d388138))

## [0.2.56](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.55...v0.2.56) - 2026-10-14

### Build System

- Update dependency prettier to v3.9.10 (#324) ([f09b0ef](https://github.com/wielorzeczownik/pulse-layer/commit/f09b0ef0b7ad60c46a946c491b236e2ada3e56a5))

### Dependencies

- Update rust crate btleplug to v0.13.5 (#326) ([082497b](https://github.com/wielorzeczownik/pulse-layer/commit/082497bb1d6e8ec9a34e2360d4bd70014f9e4578))

## [0.2.55](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.54...v0.2.55) - 2026-10-13

### Build System

- Update dependency @types/node to v26.6.5 (#321) ([b229e92](https://github.com/wielorzeczownik/pulse-layer/commit/b229e9251149cb206f0b85d15dc2b2085646a829))
- Update dependency vite to v8.3.4 (#320) ([a13338f](https://github.com/wielorzeczownik/pulse-layer/commit/a13338fabe234873600770cdb138f7d28dca3793))
- Resolve audit advisories ([b61f5db](https://github.com/wielorzeczownik/pulse-layer/commit/b61f5db2e767ebdb0e1cc3312dac1239289a2b69))
- Update dependency vite to v8.3.3 (#319) ([9747cb5](https://github.com/wielorzeczownik/pulse-layer/commit/9747cb5927f47a7d04c5035448bbc93e7da929f7))
- Update dependency typescript-eslint to v8.71.1 (#317) ([dd24526](https://github.com/wielorzeczownik/pulse-layer/commit/dd24526225b358bd390f761b1d73f8733af810e3))

### CI/CD

- Update taiki-e/install-action action to v2.87.25 (#322) ([a938006](https://github.com/wielorzeczownik/pulse-layer/commit/a938006ed63d5b36933629fb4b29d29ef909c43e))
- Update github actions (#318) ([c95016e](https://github.com/wielorzeczownik/pulse-layer/commit/c95016e1bc8a7ee48005b82980f2b882af642ec8))
- Update taiki-e/install-action action to v2.87.22 (#316) ([166a123](https://github.com/wielorzeczownik/pulse-layer/commit/166a12339a964afeb70291a2adf6a6f8617cd28c))

### Dependencies

- Update rust crate uuid to v1.28.0 (#323) ([f94dc75](https://github.com/wielorzeczownik/pulse-layer/commit/f94dc756c25062c4eb923c3d0e7a7abdd1fe36b5))

## [0.2.54](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.53...v0.2.54) - 2026-10-07

### Dependencies

- Update rust crate btleplug to v0.13.4 (#315) ([60e14ce](https://github.com/wielorzeczownik/pulse-layer/commit/60e14ce1cdd318d4002502fa2d6dd00fdbb6a0a6))

## [0.2.53](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.52...v0.2.53) - 2026-10-07

### Build System

- Resolve audit advisories ([6cd6bc6](https://github.com/wielorzeczownik/pulse-layer/commit/6cd6bc6fa424597525b4068e7b6d4d3495044d4e))

### CI/CD

- Update codelytv/pr-size-labeler action to v1.11.1 (#311) ([536aec5](https://github.com/wielorzeczownik/pulse-layer/commit/536aec587cc8cadf6d3aed937efe106dd1534a85))

### Dependencies

- Update rust crate tokio to v1.53.2 (#313) ([5be30e0](https://github.com/wielorzeczownik/pulse-layer/commit/5be30e03ce0c9eb7834c070236789ff53b142e86))

## [0.2.52](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.51...v0.2.52) - 2026-10-06

### Build System

- Update dependency eslint to v10.12.0 (#310) ([99c31cf](https://github.com/wielorzeczownik/pulse-layer/commit/99c31cf57a0b0c19a2d4b8c373fedb01abd6a0cd))
- Update dependency @types/node to v26.6.4 (#309) ([0b2a152](https://github.com/wielorzeczownik/pulse-layer/commit/0b2a15268096f92cd7668aa8655387e7123a4b24))
- Update dependency stylelint to v17.16.0 (#308) ([682510f](https://github.com/wielorzeczownik/pulse-layer/commit/682510f58ce117678f8dbb312dc29b111d25ca9a))
- Update dependency vite to v8.3.2 (#307) ([4ed8f5b](https://github.com/wielorzeczownik/pulse-layer/commit/4ed8f5b741a34790a0fbf61117af328fbfd957f8))
- Update dependency vitest to v5.0.3 (#306) ([9593cc9](https://github.com/wielorzeczownik/pulse-layer/commit/9593cc9354da79e42ef7f5b233cb2aaaf94be510))
- Update dependency typescript-eslint to v8.71.0 (#304) ([d6db027](https://github.com/wielorzeczownik/pulse-layer/commit/d6db0278312fdefe54c76c3ce109f9e6cbf43817))

### CI/CD

- Update github actions (#272) ([4ecdfe4](https://github.com/wielorzeczownik/pulse-layer/commit/4ecdfe4fef1140068153ceb339b8199798d1d6a9))

### Dependencies

- Update rust crate uuid to v1.27.0 (#312) ([8aa5f99](https://github.com/wielorzeczownik/pulse-layer/commit/8aa5f99ad4c9b9686aea27b937f231eaa8439412))

## [0.2.51](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.50...v0.2.51) - 2026-10-01

### Build System

- Update dependency eslint-plugin-sonarjs to v4.2.2 (#302) ([d442fb5](https://github.com/wielorzeczownik/pulse-layer/commit/d442fb5676a8c44694a2b2d7e1565e09e1ef5053))
- Resolve audit advisories ([522188d](https://github.com/wielorzeczownik/pulse-layer/commit/522188d30f7f1acfb9841d78e74f4ebdba92862c))
- Update dependency vitest to v5.0.2 (#301) ([dd27a65](https://github.com/wielorzeczownik/pulse-layer/commit/dd27a6570dca6c39482a1d79192555c23206cc5c))

### Dependencies

- Update rust crate btleplug to v0.13.3 (#303) ([f0f3916](https://github.com/wielorzeczownik/pulse-layer/commit/f0f39168366cfdc70464f1ef1458ff8505df9a0e))

## [0.2.50](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.49...v0.2.50) - 2026-09-29

### Bug Fixes

- Cap typescript instead of grouping (#298) ([8fccde1](https://github.com/wielorzeczownik/pulse-layer/commit/8fccde15b316d7f09ebfc4362ff260f8471980e0))

### Build System

- Update dependency @types/node to v26.6.3 (#300) ([95c6a30](https://github.com/wielorzeczownik/pulse-layer/commit/95c6a303c2e63ce8ef61d018c873045369c0b5a1))
- Update dependency vite to v8.3.1 (#295) ([8c4b283](https://github.com/wielorzeczownik/pulse-layer/commit/8c4b283532ca8aec6eebfce182e6458edf4f53a2))
- Update dependency prettier to v3.9.9 (#294) ([1867f1e](https://github.com/wielorzeczownik/pulse-layer/commit/1867f1e19ceb92c1eb05ba0d7917ecda024492b5))
- Update dependency typescript-eslint to v8.70.1 (#293) ([8cd223b](https://github.com/wielorzeczownik/pulse-layer/commit/8cd223b44586c3374018c20c81bc9038b322fc4f))
- Update dependency eslint-plugin-unicorn to v76 (#291) ([0ee6278](https://github.com/wielorzeczownik/pulse-layer/commit/0ee627878c42e217e5f16100c49cda02ec21bc00))

### Miscellaneous

- Group typescript+typescript-eslint (#297) ([effc3ad](https://github.com/wielorzeczownik/pulse-layer/commit/effc3ad12ac9c8827f53f4a735a66dad79cfcfce))
- Enable vulnerabilityAlerts (#296) ([8c5108c](https://github.com/wielorzeczownik/pulse-layer/commit/8c5108cc38c01fa53bc729d94273043a37d182d9))

## [0.2.49](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.48...v0.2.49) - 2026-09-24

### Build System

- Update dependency eslint to v10.11.0 (#290) ([a54596a](https://github.com/wielorzeczownik/pulse-layer/commit/a54596a6dacc9c8eb20eab49cbe281f90a2def33))
- Update dependency @types/node to v26.6.2 (#289) ([d343630](https://github.com/wielorzeczownik/pulse-layer/commit/d3436301621c21e6430bccc18cd048ee1573716f))

### Dependencies

- Update rust crate btleplug to v0.13.2 (#292) ([233fdad](https://github.com/wielorzeczownik/pulse-layer/commit/233fdad6be8040bff1616fed40ec0b9b9513029b))

## [0.2.48](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.47...v0.2.48) - 2026-09-21

### Build System

- Update dependency prettier to v3.9.8 (#287) ([0410506](https://github.com/wielorzeczownik/pulse-layer/commit/0410506e3c28b62ee43c777d5019d22202425261))
- Update dependency eslint-plugin-unicorn to v75 (#285) ([7f8734f](https://github.com/wielorzeczownik/pulse-layer/commit/7f8734f7d0ef01e91d2a29c1ce34d08a14b761bb))
- Update dependency vitest to v5 (#264) ([7f4a587](https://github.com/wielorzeczownik/pulse-layer/commit/7f4a587a3890be5299fbe4cc6e09e0b51e16eb7d))
- Update html-eslint monorepo to v0.66.1 (#286) ([a3d4678](https://github.com/wielorzeczownik/pulse-layer/commit/a3d4678754f3b816534bf16c5f89e7f6bb0f6372))
- Update dependency prettier to v3.9.7 (#284) ([4d4fce3](https://github.com/wielorzeczownik/pulse-layer/commit/4d4fce3ed91952994b5ee7f2a30e6e8ab0bf6655))
- Update dependency @types/node to v26.6.1 (#283) ([d0ac193](https://github.com/wielorzeczownik/pulse-layer/commit/d0ac19353a7923568fbc9c682c969b67971e3396))
- Update dependency eslint-plugin-sonarjs to v4.2.1 (#282) ([c9ee679](https://github.com/wielorzeczownik/pulse-layer/commit/c9ee679e3a94f35ab45b686ce3847d11caaf4ca8))
- Update dependency autoprefixer to v10.6.1 (#281) ([a70e579](https://github.com/wielorzeczownik/pulse-layer/commit/a70e579a54f60f4bac8ee62bd7d4e3ea1f0d46ca))
- Update html-eslint monorepo to v0.66.0 (#280) ([aafa64f](https://github.com/wielorzeczownik/pulse-layer/commit/aafa64f0bbeb55247930e1bb4d84fa110abb01cf))
- Update dependency autoprefixer to v10.6.0 (#279) ([cba285d](https://github.com/wielorzeczownik/pulse-layer/commit/cba285d6bd0b7b5af0fa1e0d03082f5bbcc89f76))
- Update dependency vite to v8.3.0 (#278) ([22855ec](https://github.com/wielorzeczownik/pulse-layer/commit/22855ec5ba9805df2e59a3368a190321b5cefa9d))
- Update dependency autoprefixer to v10.5.6 (#277) ([f129ec1](https://github.com/wielorzeczownik/pulse-layer/commit/f129ec1b425066da188999aaaf305fca17e86729))

### Dependencies

- Update rust crate btleplug to v0.13.1 (#288) ([29f3081](https://github.com/wielorzeczownik/pulse-layer/commit/29f3081514cf3f0d1fe4780aa7785c9381ada7b8))

## [0.2.47](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.46...v0.2.47) - 2026-09-13

### Build System

- Update dependency @types/node to v26.5.1 (#275) ([9bcada2](https://github.com/wielorzeczownik/pulse-layer/commit/9bcada24a2c3301bd425f0ef3cecc86753f2d72a))
- Update dependency typescript-eslint to v8.70.0 (#274) ([fb9dfe6](https://github.com/wielorzeczownik/pulse-layer/commit/fb9dfe683c7e1b113b45d4f4c2576fdd13f080f2))
- Update dependency @types/node to v26.5.0 (#273) ([02f21b2](https://github.com/wielorzeczownik/pulse-layer/commit/02f21b2e750c98f5cc1cac6b4373e66ec05c4462))

### Dependencies

- Update rust crate uuid to v1.26.1 (#276) ([2566825](https://github.com/wielorzeczownik/pulse-layer/commit/2566825d1d26680e08c078f79f475e978fac907d))

## [0.2.46](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.45...v0.2.46) - 2026-09-09

### Build System

- Resolve audit advisories ([9490b5e](https://github.com/wielorzeczownik/pulse-layer/commit/9490b5ee21c3dd534aaf27edfdf1b93ac5b41720))
- Update dependency stylelint to v17.15.0 (#268) ([508cae5](https://github.com/wielorzeczownik/pulse-layer/commit/508cae5300d78c3c57bd0e3bb18f0bc97f0c676f))
- Update dependency eslint to v10.10.0 (#267) ([7a3cc21](https://github.com/wielorzeczownik/pulse-layer/commit/7a3cc21d565bd41c225d0e169d246e251782b6dc))
- Update dependency autoprefixer to v10.5.5 (#266) ([9b6afaf](https://github.com/wielorzeczownik/pulse-layer/commit/9b6afaf3ef071ce92491903db255090a3db4009b))
- Update dependency @types/node to v26.4.1 (#261) ([b48468c](https://github.com/wielorzeczownik/pulse-layer/commit/b48468c87198c53446057ee65bbb1d5c669133ba))

### CI/CD

- Update taiki-e/install-action action to v2.87.4 (#271) ([3c319ec](https://github.com/wielorzeczownik/pulse-layer/commit/3c319eca980c5482aa6e547b759a9eb115c9c186))
- Update github actions (#269) ([6501474](https://github.com/wielorzeczownik/pulse-layer/commit/6501474319e101de6e1d3d1c53123c33013bd1c4))
- Update taiki-e/install-action action to v2.87.2 (#265) ([3e1e939](https://github.com/wielorzeczownik/pulse-layer/commit/3e1e939c1419c434bee0551c676788f7f598aaea))
- Update softprops/action-gh-release action to v3.0.3 (#263) ([2682f97](https://github.com/wielorzeczownik/pulse-layer/commit/2682f97eea64603c1c4cf1f195ae75009c780085))
- Update taiki-e/install-action action to v2.87.1 (#262) ([ccff0a6](https://github.com/wielorzeczownik/pulse-layer/commit/ccff0a6ede8cbee7faf54790737fd74d4b8c8148))
- Update taiki-e/install-action action to v2.87.0 (#260) ([0406ef4](https://github.com/wielorzeczownik/pulse-layer/commit/0406ef469f075ec5c004bdf6bf8179cebef01e21))

### Dependencies

- Update rust crate dirs to v7 (#270) ([4abddab](https://github.com/wielorzeczownik/pulse-layer/commit/4abddab329866f40b0f18a4161a8de85f8f15065))

## [0.2.45](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.44...v0.2.45) - 2026-09-04

### Build System

- Update dependency typescript-eslint to v8.69.0 (#259) ([980a07c](https://github.com/wielorzeczownik/pulse-layer/commit/980a07c78a4602bb7d6b80b9c03b23580890db2a))
- Resolve audit advisories ([d7f0417](https://github.com/wielorzeczownik/pulse-layer/commit/d7f041752c5dc1d086ad7d457b9d52f2d6850b80))

### CI/CD

- Update taiki-e/install-action action to v2.86.8 (#257) ([e00be55](https://github.com/wielorzeczownik/pulse-layer/commit/e00be55242c984de5328610e332771dfcec323ec))

### Dependencies

- Update rust crate btleplug to 0.13.0 (#258) ([a27117d](https://github.com/wielorzeczownik/pulse-layer/commit/a27117dad96e792b8c55dfe4dc702e5df0e01857))

## [0.2.44](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.43...v0.2.44) - 2026-09-01

### Build System

- Update dependency eslint-plugin-unicorn to v74 (#256) ([4bb64aa](https://github.com/wielorzeczownik/pulse-layer/commit/4bb64aab06d4d10f48dbf4f0616e2d7b35521afc))
- Update dependency @types/node to v26.4.0 (#253) ([9887d3d](https://github.com/wielorzeczownik/pulse-layer/commit/9887d3d7f005bcde209e17de87f1627048e67437))
- Update dependency typescript-eslint to v8.68.0 (#252) ([2ac674b](https://github.com/wielorzeczownik/pulse-layer/commit/2ac674bae8bbfffc0d2f61dbd947a9c89dd0b852))
- Update dependency @types/node to v26.3.0 (#251) ([045eacc](https://github.com/wielorzeczownik/pulse-layer/commit/045eaccf9b47466169da99f5bbb42cb9eff21aea))
- Update dependency eslint to v10.9.1 (#250) ([96f9d1b](https://github.com/wielorzeczownik/pulse-layer/commit/96f9d1b46d1ab9c66a3d5217e02e7a91f6f263a8))

### CI/CD

- Update taiki-e/install-action action to v2.86.7 (#255) ([3523d44](https://github.com/wielorzeczownik/pulse-layer/commit/3523d44e03c8067b4c51ea0c41697bf57c69cda0))
- Update taiki-e/install-action action to v2.86.4 (#249) ([f38d145](https://github.com/wielorzeczownik/pulse-layer/commit/f38d145c18c89491568707908003c641056a9ded))

### Dependencies

- Update rust crate uuid to v1.26.0 (#254) ([683ca40](https://github.com/wielorzeczownik/pulse-layer/commit/683ca405253d1277efab840d50880e134fdeab91))

## [0.2.43](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.42...v0.2.43) - 2026-08-26

### Build System

- Update dependency eslint to v10.9.0 (#247) ([c44df8a](https://github.com/wielorzeczownik/pulse-layer/commit/c44df8a3a07d8d0a9e2519c6ca32bd2cad8cee89))
- Update dependency vite to v8.2.2 (#245) ([9fafd0b](https://github.com/wielorzeczownik/pulse-layer/commit/9fafd0b1d97b33e321db6df255f37b1484f4f99d))
- Update dependency vitest to v4.1.11 (#243) ([98cfed3](https://github.com/wielorzeczownik/pulse-layer/commit/98cfed357bccb92c0a5763d31dcd75a393ed88b8))
- Update html-eslint monorepo to v0.65.0 (#241) ([1c04674](https://github.com/wielorzeczownik/pulse-layer/commit/1c0467427d777162169a091261006e5301bf5649))

### CI/CD

- Update taiki-e/install-action action to v2.86.3 (#246) ([8816de3](https://github.com/wielorzeczownik/pulse-layer/commit/8816de3eee205b379e4769fc211ef9d3640de9d4))
- Update taiki-e/install-action action to v2.86.1 (#244) ([0861e7e](https://github.com/wielorzeczownik/pulse-layer/commit/0861e7e8f996c6c9860cdf9b769fd8e493a39284))
- Update taiki-e/install-action action to v2.85.13 (#242) ([614e432](https://github.com/wielorzeczownik/pulse-layer/commit/614e4324c4b4a89a6b7af279ecd480d14bc1ee81))
- Update taiki-e/install-action action to v2.85.12 (#240) ([39608b8](https://github.com/wielorzeczownik/pulse-layer/commit/39608b8099ed928cad64975006208095c4329c0a))
- Update github actions (#235) ([867dfd0](https://github.com/wielorzeczownik/pulse-layer/commit/867dfd034454f4edab96b5feb503ba6bb2eb705e))

### Dependencies

- Update rust crate uuid to v1.25.0 (#248) ([fadb778](https://github.com/wielorzeczownik/pulse-layer/commit/fadb778d83e9962667701b89a7dc9761f036f79b))

## [0.2.42](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.41...v0.2.42) - 2026-08-18

### Build System

- Update dependency stylelint-config-recess-order to v7.8.0 (#238) ([5afa559](https://github.com/wielorzeczownik/pulse-layer/commit/5afa5594bf5722824a2603f4d54c68beaec11be4))
- Update dependency typescript-eslint to v8.67.0 (#236) ([7e81879](https://github.com/wielorzeczownik/pulse-layer/commit/7e81879516ee7c915a5ed7ac54640ab6557e2fd0))

### Dependencies

- Update rust crate uuid to v1.24.1 (#239) ([51d94ac](https://github.com/wielorzeczownik/pulse-layer/commit/51d94acd536f8c0ab4bb5c4cb1be2c185626b616))

## [0.2.41](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.40...v0.2.41) - 2026-08-14

### Build System

- Update dependency @types/node to v26.2.0 (#234) ([94b7d29](https://github.com/wielorzeczownik/pulse-layer/commit/94b7d29969cd675f6410b5215b3b307713ba356d))
- Update dependency eslint to v10.8.1 (#233) ([c2338d5](https://github.com/wielorzeczownik/pulse-layer/commit/c2338d5b995d99b98240752b5f167234f9d9b629))
- Update dependency vite to v8.2.1 (#231) ([36c68f1](https://github.com/wielorzeczownik/pulse-layer/commit/36c68f17fa53336efae6f58e245f28839b0fc9d4))
- Resolve audit advisories ([c33f730](https://github.com/wielorzeczownik/pulse-layer/commit/c33f730c47978d083bbde2cc70821c9572d7fcb9))
- Resolve audit advisories ([9a41127](https://github.com/wielorzeczownik/pulse-layer/commit/9a4112708da36bdbe563478b699288caac3051fd))

### CI/CD

- Update davidanson/markdownlint-cli2-action action to v24.2.0 (#232) ([20a6d29](https://github.com/wielorzeczownik/pulse-layer/commit/20a6d29d2dfa0601124932e3ed9db1f01a894352))
- Update taiki-e/install-action action to v2.85.7 (#230) ([355fd63](https://github.com/wielorzeczownik/pulse-layer/commit/355fd63b206c77ec5170121e45776970fc3866d1))
- Update taiki-e/install-action action to v2.85.6 (#229) ([7095189](https://github.com/wielorzeczownik/pulse-layer/commit/70951897ccf21f35f2f0acc213ce4cb0f862d819))
- Update taiki-e/install-action action to v2.85.5 (#228) ([7dca08f](https://github.com/wielorzeczownik/pulse-layer/commit/7dca08f239191e97e88a23aa3d90f17778189c7b))

### Dependencies

- Update rust crate futures to v0.3.34 (#237) ([6edd945](https://github.com/wielorzeczownik/pulse-layer/commit/6edd945b701486f83d7edf4189a27709508a9b92))

## [0.2.40](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.39...v0.2.40) - 2026-08-06

### Bug Fixes

- Restore plain @mentions for human authors so avatars render ([cdbe77b](https://github.com/wielorzeczownik/pulse-layer/commit/cdbe77bd4fcb628b07cff86b019e8aa64eaef2e3))

### Build System

- Update dependency eslint-plugin-unicorn to v73 (#227) ([fe431f3](https://github.com/wielorzeczownik/pulse-layer/commit/fe431f3a26a6b20a8f9cb5906816e363622dff4c))

## [0.2.39](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.38...v0.2.39) - 2026-08-06

### Bug Fixes

- Link bot authors and pull requests in the release notes ([ad551fa](https://github.com/wielorzeczownik/pulse-layer/commit/ad551fa75912e00f27122aca147367bf5c148019))
- Cover every dependency manifest in the label rules ([3e9fd17](https://github.com/wielorzeczownik/pulse-layer/commit/3e9fd17d0a2a6835615035e88eaebf6f4899859b))

### Refactoring

- Collapse the two assign steps into one ([6e0de55](https://github.com/wielorzeczownik/pulse-layer/commit/6e0de550f803305bb2033cf7d53c2c51d650dbaf))

### Documentation

- Drop the redundant comment above commit_preprocessors ([f595224](https://github.com/wielorzeczownik/pulse-layer/commit/f595224e1ec0df7585dd3d8af9f691f0d60707ee))

### Styling

- Drop the no-op whitespace trim inside the profile url ([f57baf7](https://github.com/wielorzeczownik/pulse-layer/commit/f57baf7158f7c0ac21c06a691ebf768f737655ac))

### Build System

- Update dependency typescript-eslint to v8.66.0 (#226) ([c10be13](https://github.com/wielorzeczownik/pulse-layer/commit/c10be13b17ff63268d736d151669bf4acb8057cd))
- Resolve audit advisories ([9a70d26](https://github.com/wielorzeczownik/pulse-layer/commit/9a70d266539a65a4b3722c08b7ec2a740dbd0e4c))

### CI/CD

- Update taiki-e/install-action action to v2.85.4 (#225) ([ab8b7c2](https://github.com/wielorzeczownik/pulse-layer/commit/ab8b7c2f244102f9a6cbf0596e4b25a8097ea42e))
- Publish through a deployment environment ([e43b0be](https://github.com/wielorzeczownik/pulse-layer/commit/e43b0beac0b2caaf22a5a84dc95726fe157cc24d))
- Update taiki-e/install-action action to v2.85.3 (#223) ([1f2e975](https://github.com/wielorzeczownik/pulse-layer/commit/1f2e97579c81afe5c493fccdf5813caada8c66fb))

### Other

- Ci/labels and automation (#224) ([ddf00f7](https://github.com/wielorzeczownik/pulse-layer/commit/ddf00f7850a63f84590d45228e5159ce7d3edab1))

## [0.2.38](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.37...v0.2.38) - 2026-08-02

### Build System

- Update dependency vite to v8.2.0 (#222) ([70bcf69](https://github.com/wielorzeczownik/pulse-layer/commit/70bcf69b11a1c46d2314856d004a0d664e56749a))

### CI/CD

- Update taiki-e/install-action action to v2.85.2 (#221) ([8fca397](https://github.com/wielorzeczownik/pulse-layer/commit/8fca39775e7c5065c87ae5a289cea35b34dbce67))
- Update taiki-e/install-action action to v2.85.1 (#220) ([a5b886b](https://github.com/wielorzeczownik/pulse-layer/commit/a5b886bf3d868e344823c354b2e54aef3722c429))
- Sign bot commits via GitHub API (qoomon create-commit/create-tag) ([ffe37c3](https://github.com/wielorzeczownik/pulse-layer/commit/ffe37c3355db131ea78c537103ecb4dbdb4334c3))

## [0.2.37](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.36...v0.2.37) - 2026-07-30

### Build System

- Update dependency @types/node to v26.1.2 ([915a669](https://github.com/wielorzeczownik/pulse-layer/commit/915a6694eb832ad522456be18a2aef3d43e67c8c))
- Resolve audit advisories ([538461d](https://github.com/wielorzeczownik/pulse-layer/commit/538461d4b99ee0e7b4b5a5697c3399f3991e8154))

### CI/CD

- Update taiki-e/install-action action to v2.85.0 ([ad18079](https://github.com/wielorzeczownik/pulse-layer/commit/ad1807981bc956811b94f304684bcdbe56cec3ef))

## [0.2.36](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.35...v0.2.36) - 2026-07-30

### CI/CD

- Split the audit into cargo and npm jobs ([1031c86](https://github.com/wielorzeczownik/pulse-layer/commit/1031c86c8ff91387787416aa61eb529e058f3450))

## [0.2.35](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.34...v0.2.35) - 2026-07-30

### Bug Fixes

- Disable cargo audit colour so the advisory report stays readable ([eaa1c38](https://github.com/wielorzeczownik/pulse-layer/commit/eaa1c38fb48fe1ee0c2f757274a53beab19047e5))

### Build System

- Resolve audit advisories ([793ce66](https://github.com/wielorzeczownik/pulse-layer/commit/793ce66a522b7e56c15132a3a6d1704bb7a81ad9))

## [0.2.34](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.33...v0.2.34) - 2026-07-30

### Dependencies

- Update rust crate tokio to v1.53.1 ([a6078ee](https://github.com/wielorzeczownik/pulse-layer/commit/a6078eed270acded14e377ef2616b3b87e66e601))

## [0.2.33](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.32...v0.2.33) - 2026-07-30

### Build System

- Update dependency prettier to v3.9.6 ([21d410f](https://github.com/wielorzeczownik/pulse-layer/commit/21d410f7dd98dd54910c882dfc4a28ade50cd3eb))
- Update dependency eslint to v10.8.0 ([95f9dfc](https://github.com/wielorzeczownik/pulse-layer/commit/95f9dfc65a9aa9387d27f27fdf1ef284032ef712))
- Update dependency typescript-eslint to v8.65.0 ([b58315e](https://github.com/wielorzeczownik/pulse-layer/commit/b58315e311658a8e13ca6f8e798811d969e9d7da))

### CI/CD

- Fall back to a placeholder when a release has no user-facing commits ([b935e38](https://github.com/wielorzeczownik/pulse-layer/commit/b935e38e322e766f1108fe05b66760ce4e651638))

## [0.2.32](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.31...v0.2.32) - 2026-07-30

### Bug Fixes

- Stop panicking on multi-byte input in the hex colour field ([8c839fa](https://github.com/wielorzeczownik/pulse-layer/commit/8c839fa34628fcfd7d38d661215e5a572cad377e))
- Serialise overlay frames instead of interpolating them into json ([f8bff4f](https://github.com/wielorzeczownik/pulse-layer/commit/f8bff4fcc24b8021ca4cba9427f2ffec92dc1f01))

### Documentation

- Document the settings file and every check ci runs ([7d14994](https://github.com/wielorzeczownik/pulse-layer/commit/7d1499419565b085f237a24c11101e3234859fcb))

### Testing

- Extract the zone table and cover it with vitest ([4d8fbf8](https://github.com/wielorzeczownik/pulse-layer/commit/4d8fbf82626f917d9cea9ac523cc64420fd5cffe))
- Cover the ble protocol, colour parsing, locale choice and overlay frames ([c1ec301](https://github.com/wielorzeczownik/pulse-layer/commit/c1ec30189b3b0b39c93e87cbe571ec69fdef42bd))

### Styling

- Group the release outputs into one redirect for shellcheck ([661c2ef](https://github.com/wielorzeczownik/pulse-layer/commit/661c2ef2e3ddff14b7d2703cbf738b2b1b2b88b3))

### Build System

- Install the overlay from the lockfile and track its real inputs ([d684cee](https://github.com/wielorzeczownik/pulse-layer/commit/d684ceec8e5dc33a4c7f66c70a69e9eca90bcb00))
- Pin action digests and group related renovate updates ([a414af5](https://github.com/wielorzeczownik/pulse-layer/commit/a414af586d54c8d45cf2a6c8e41a6ed6547fc5c4))

### CI/CD

- Refresh the lockfile with cargo metadata instead of a full build ([7c8d7fe](https://github.com/wielorzeczownik/pulse-layer/commit/7c8d7fe6bb0b5a67df6f076eefe1423fb2859828))
- Track unresolved advisories in an issue instead of failing silently ([04224d4](https://github.com/wielorzeczownik/pulse-layer/commit/04224d459aace392edc2bf46f304655546c72343))
- Never cancel a release in flight and pin the build environment ([87fac32](https://github.com/wielorzeczownik/pulse-layer/commit/87fac3205e2141daae40fa1d640825101bf7f0aa))
- Gate validate jobs on changed paths and pin every action ([8b191dc](https://github.com/wielorzeczownik/pulse-layer/commit/8b191dcf6935a25383431cf2d4d15b49ccfb5f0a))

## [0.2.31](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.30...v0.2.31) - 2026-07-23

### Dependencies

- Update rust crate serde_json to v1.0.151 ([99f777e](https://github.com/wielorzeczownik/pulse-layer/commit/99f777ecf2a1422ef3a006e079130403bf493558))

## [0.2.30](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.29...v0.2.30) - 2026-07-23

### Build System

- Update dependency stylelint to v17.14.1 ([6363939](https://github.com/wielorzeczownik/pulse-layer/commit/6363939b7ae8fa9a6fde1fa287a5c77902438fa9))

## [0.2.29](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.28...v0.2.29) - 2026-07-22

### Build System

- Resolve audit advisories ([245adbc](https://github.com/wielorzeczownik/pulse-layer/commit/245adbc547e7970024b14be08b678803e8508caa))

### Dependencies

- Update rust crate serde to v1.0.229 ([f83921c](https://github.com/wielorzeczownik/pulse-layer/commit/f83921c745a493d7781ba4ec68804e3c2bba099e))
- Update rust crate anyhow to v1.0.104 ([6278986](https://github.com/wielorzeczownik/pulse-layer/commit/62789863e309468ff6157ecdc6e3c48633d1b36d))

## [0.2.28](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.27...v0.2.28) - 2026-07-21

### Build System

- Resolve audit advisories ([db37d47](https://github.com/wielorzeczownik/pulse-layer/commit/db37d4713e185cf383b272ad1cc86c814b1b2b80))

### CI/CD

- Update actions/setup-node action to v7 ([b30f6ea](https://github.com/wielorzeczownik/pulse-layer/commit/b30f6eaf4cd3731c89ce3bc134bd8349b84d07b1))
- Update actions/setup-node action to v6.5.0 ([2402cb4](https://github.com/wielorzeczownik/pulse-layer/commit/2402cb400a9f62a0623ab41ba9a38a961ae98514))
- Update softprops/action-gh-release action to v3.0.2 ([c42d14e](https://github.com/wielorzeczownik/pulse-layer/commit/c42d14e9c0f3dcc68f7c8ddc01734dfce1842ddc))

### Dependencies

- Update rust crate futures to v0.3.33 ([de8d0c9](https://github.com/wielorzeczownik/pulse-layer/commit/de8d0c9ba6c130d187975bd8bf4dd861a209177e))

## [0.2.27](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.26...v0.2.27) - 2026-07-20

### Dependencies

- Update rust crate tokio to v1.53.0 ([f044ac8](https://github.com/wielorzeczownik/pulse-layer/commit/f044ac82697c0f770f1565c68be816a8e0d9fe1d))

## [0.2.26](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.25...v0.2.26) - 2026-07-20

### Build System

- Update dependency autoprefixer to v10.5.4 ([8df5934](https://github.com/wielorzeczownik/pulse-layer/commit/8df5934107e7aa7308ec2530c502d7c49c69c5f4))
- Update dependency vite to v8.1.5 ([9dcb08a](https://github.com/wielorzeczownik/pulse-layer/commit/9dcb08a8987db64d8e197d37156208786cf5177c))
- Update dependency eslint-plugin-simple-import-sort to v14 ([b3b1e62](https://github.com/wielorzeczownik/pulse-layer/commit/b3b1e6254cd696bd30fee771049f4d7feb812c6f))

### CI/CD

- Update taiki-e/install-action action to v2.83.2 ([6fc5a4d](https://github.com/wielorzeczownik/pulse-layer/commit/6fc5a4d4f29bbe1e15090e3b0c14d5692922e388))

### Dependencies

- Update rust crate tokio to v1.52.4 ([5800892](https://github.com/wielorzeczownik/pulse-layer/commit/5800892522a5b053fe9060d04b4aa6b73a057679))

## [0.2.25](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.24...v0.2.25) - 2026-07-19

### Dependencies

- Update rust crate uuid to v1.24.0 ([c303521](https://github.com/wielorzeczownik/pulse-layer/commit/c303521c95b9a2b473e60f7d1abdf63106317e88))

## [0.2.24](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.23...v0.2.24) - 2026-07-19

### Build System

- Update dependency eslint-plugin-sonarjs to v4.2.0 ([1139461](https://github.com/wielorzeczownik/pulse-layer/commit/11394617b6725b028bb2c1f2bf434381237caa92))

## [0.2.23](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.22...v0.2.23) - 2026-07-18

### Build System

- Update dependency typescript-eslint to v8.64.0 ([661457c](https://github.com/wielorzeczownik/pulse-layer/commit/661457cea9463da9516887814613c851d4437427))
- Update dependency autoprefixer to v10.5.3 ([58405dc](https://github.com/wielorzeczownik/pulse-layer/commit/58405dcc4d46e5dad2277609532a0afcd6819f6a))
- Update dependency eslint-plugin-unicorn to v72 ([f28b7ad](https://github.com/wielorzeczownik/pulse-layer/commit/f28b7ad4dd00ca074cc623fd8750a53b05e56839))

### CI/CD

- Update taiki-e/install-action action to v2.83.1 ([7de88b0](https://github.com/wielorzeczownik/pulse-layer/commit/7de88b03bffcc76d8ca484dbd910f5cef6c54a0c))
- Update taiki-e/install-action action to v2.83.0 ([c7d9489](https://github.com/wielorzeczownik/pulse-layer/commit/c7d9489f68c33bf391e0ac9b5aaef12841216651))

## [0.2.22](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.21...v0.2.22) - 2026-07-16

### CI/CD

- Update taiki-e/install-action action to v2.82.11 ([be11eb6](https://github.com/wielorzeczownik/pulse-layer/commit/be11eb65a6534c9b8a7e4f6c468c7ecbe0c3b2ae))

### Dependencies

- Update rust crate uuid to v1.23.5 ([46c92ba](https://github.com/wielorzeczownik/pulse-layer/commit/46c92baaaa74d21a69bfa5f3465c97b90e87a219))

## [0.2.21](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.20...v0.2.21) - 2026-07-14

### Build System

- Update dependency @html-eslint/eslint-plugin to v0.64.0 ([343fddf](https://github.com/wielorzeczownik/pulse-layer/commit/343fddf0f677b73c44f2534fdd639f11c1c3e4ac))
- Update dependency eslint to v10.7.0 ([1de6e0d](https://github.com/wielorzeczownik/pulse-layer/commit/1de6e0ddeafb70005fb0748da681770f59dd0f0b))

### CI/CD

- Update taiki-e/install-action action to v2.82.10 ([6cd03fe](https://github.com/wielorzeczownik/pulse-layer/commit/6cd03fe2981d13d1a965d6b8075c05b8b736501f))

## [0.2.20](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.19...v0.2.20) - 2026-07-13

### Build System

- Update dependency @html-eslint/parser to v0.64.0 ([d5a3fb3](https://github.com/wielorzeczownik/pulse-layer/commit/d5a3fb3bc89225190360bdec0601be1b6746cddd))
- Update dependency prettier to v3.9.5 ([078f512](https://github.com/wielorzeczownik/pulse-layer/commit/078f512028d6d18fd6a83181dc20a9ed90b4546b))

### CI/CD

- Update taiki-e/install-action action to v2.82.9 ([3fb26e5](https://github.com/wielorzeczownik/pulse-layer/commit/3fb26e50a890787585a50a85ffa2033eb2e02c72))

## [0.2.19](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.18...v0.2.19) - 2026-07-12

### Build System

- Update dependency vite to v8.1.4 ([0a78404](https://github.com/wielorzeczownik/pulse-layer/commit/0a7840416787125d82f0b1b89d9ba33fb649e855))

## [0.2.18](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.17...v0.2.18) - 2026-07-11

### Build System

- Update dependency @types/node to v26.1.1 ([fb6b992](https://github.com/wielorzeczownik/pulse-layer/commit/fb6b992be33a492ec41121f4193a20d8d7343fd6))

### CI/CD

- Update taiki-e/install-action action to v2.82.8 ([b509835](https://github.com/wielorzeczownik/pulse-layer/commit/b5098355daae664a87cf2227b66fc6bebe6b2d58))
- Update davidanson/markdownlint-cli2-action action to v24 ([c833005](https://github.com/wielorzeczownik/pulse-layer/commit/c833005177f149fdc85bf3f5362cf0e2216b80ad))

## [0.2.17](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.16...v0.2.17) - 2026-07-10

### Performance

- Compress assets ([c5ed447](https://github.com/wielorzeczownik/pulse-layer/commit/c5ed447bbf529623e395631ee4522a51642e7918))

### Build System

- Update dependency eslint-plugin-unicorn to v71.1.0 ([e490815](https://github.com/wielorzeczownik/pulse-layer/commit/e49081542b3acd5c3486c38871b7e065f75800db))

## [0.2.16](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.15...v0.2.16) - 2026-07-09

### Build System

- Update dependency typescript-eslint to v8.63.0 ([6e27ee9](https://github.com/wielorzeczownik/pulse-layer/commit/6e27ee9ecc62ec6973ad95c3ad7a265095f39805))

## [0.2.15](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.14...v0.2.15) - 2026-07-09

### Documentation

- Add app and overlay screenshots to README ([60413ba](https://github.com/wielorzeczownik/pulse-layer/commit/60413ba0d15c5756f92c8020343446f5926cc05e))

### Build System

- Update dependency eslint-plugin-unicorn to v71 ([b4adccd](https://github.com/wielorzeczownik/pulse-layer/commit/b4adccd23c3eac35cbe477123025eabba125ad9b))

### CI/CD

- Update taiki-e/install-action action to v2.82.7 ([b4d1dfa](https://github.com/wielorzeczownik/pulse-layer/commit/b4d1dfaa271dd11209c95f72111076ff5169a2d8))

## [0.2.14](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.13...v0.2.14) - 2026-07-07

### Build System

- Update dependency vite to v8.1.3 ([3bc8d8e](https://github.com/wielorzeczownik/pulse-layer/commit/3bc8d8e05bd76070bada422f6b5a211286b3e061))

## [0.2.13](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.12...v0.2.13) - 2026-07-07

### Build System

- Update dependency @types/node to v26.1.0 ([83d964e](https://github.com/wielorzeczownik/pulse-layer/commit/83d964eaebe97fd7ed5b7e7e8da4806713a018a5))
- Update dependency eslint-plugin-unicorn to v70 ([4c2bcc2](https://github.com/wielorzeczownik/pulse-layer/commit/4c2bcc2936670f7e096620dd0b3f726ff835230f))
- Update dependency typescript-eslint to v8.62.1 ([5942c3b](https://github.com/wielorzeczownik/pulse-layer/commit/5942c3b37bfda9daff1e500e21d0e4b38e9db070))
- Update dependency prettier to v3.9.4 ([a44cae0](https://github.com/wielorzeczownik/pulse-layer/commit/a44cae0937d7cb9a30d47729f1799879dd1b1e00))

### CI/CD

- Update taiki-e/install-action action to v2.82.6 ([f9c17fa](https://github.com/wielorzeczownik/pulse-layer/commit/f9c17fa7316e6a376ce00e0a2343bd540c37c2b8))

## [0.2.12](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.11...v0.2.12) - 2026-07-07

### Refactoring

- Colocate constants/types and name magic values ([bbc3d30](https://github.com/wielorzeczownik/pulse-layer/commit/bbc3d304f44c9958594fa5136617a6461d6ae7f8))
- Colocate constants and types ([4cb569d](https://github.com/wielorzeczownik/pulse-layer/commit/4cb569d336fa0adf3299657c0b9aba7ba9b382f9))

### Build System

- Update dependency prettier to v3.9.1 (#160) ([52753ee](https://github.com/wielorzeczownik/pulse-layer/commit/52753eeab4418eec32e71e42b0f68b5d92e369ca))
- Update dependency prettier to v3.9.0 (#159) ([8d8a8c8](https://github.com/wielorzeczownik/pulse-layer/commit/8d8a8c84bcb3bb2800a9e097a4d4611ceb96c57d))
- Update dependency eslint to v10.6.0 (#158) ([037ac46](https://github.com/wielorzeczownik/pulse-layer/commit/037ac4677b9fc0bdbce8d3ff8b8f2bc867398ada))
- Update dependency prettier to v3.8.5 (#157) ([08eb574](https://github.com/wielorzeczownik/pulse-layer/commit/08eb574aa5340f70ac260963d7cac5016b1ad678))

### CI/CD

- Split changelog config and attest release artifacts ([fe2183f](https://github.com/wielorzeczownik/pulse-layer/commit/fe2183fdb68e2546a5001188777f4161db1691e4))
- Update taiki-e/install-action action to v2.82.3 (#161) ([adcd762](https://github.com/wielorzeczownik/pulse-layer/commit/adcd7626d4d3120d27352025774f9d2ac92bfc86))

### Miscellaneous

- Adopt clippy pedantic and stricter eslint rules ([e5887b5](https://github.com/wielorzeczownik/pulse-layer/commit/e5887b5d5219f2db150efa8bd3211705d61c8245))

## [0.2.11](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.10...v0.2.11) - 2026-06-29

### Build System

- Update dependency stylelint to v17.14.0 (#155) ([f48ce53](https://github.com/wielorzeczownik/pulse-layer/commit/f48ce53021702c40c1ac2a871154dd7496ed3d35))

### CI/CD

- Update taiki-e/install-action action to v2.82.2 (#154) ([83630d7](https://github.com/wielorzeczownik/pulse-layer/commit/83630d73deaac1ac2f0320c33bea53b9ee6b4ad7))

### Dependencies

- Update rust crate anyhow to v1.0.103 (#156) ([afb3a3c](https://github.com/wielorzeczownik/pulse-layer/commit/afb3a3cffe57ff85823faf4fcb20dd71791ee366))

## [0.2.10](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.9...v0.2.10) - 2026-06-28

### Build System

- Update dependency autoprefixer to v10.5.2 (#151) ([c2e1e79](https://github.com/wielorzeczownik/pulse-layer/commit/c2e1e795a3ac31a737f389f0320e03a9b4e5606d))
- Update dependency @types/node to v26.0.1 (#150) ([bd80dfc](https://github.com/wielorzeczownik/pulse-layer/commit/bd80dfc99103627df7740d179f8f03008577d8bc))
- Update dependency vite to v8.1.0 (#148) ([a214e57](https://github.com/wielorzeczownik/pulse-layer/commit/a214e57bd00e0437e7255b5c970bef876770c348))
- Update dependency typescript-eslint to v8.62.0 (#145) ([63ad760](https://github.com/wielorzeczownik/pulse-layer/commit/63ad76097972b48f8a4beb26562bacf19af4fb71))
- Update dependency autoprefixer to v10.5.1 (#146) ([9113669](https://github.com/wielorzeczownik/pulse-layer/commit/9113669f87377c7330c953e65dbfbfd47bb4e188))
- Update dependency eslint-plugin-unicorn to v68 ([0f127e6](https://github.com/wielorzeczownik/pulse-layer/commit/0f127e649843624cc782b5225eeb7d7ceddaa41d))

### CI/CD

- Update taiki-e/install-action action to v2.82.1 (#149) ([ffa44fc](https://github.com/wielorzeczownik/pulse-layer/commit/ffa44fcd4cdfa65b0e298fb50c25e00a823b675e))
- Update softprops/action-gh-release action to v3.0.1 (#147) ([b34029a](https://github.com/wielorzeczownik/pulse-layer/commit/b34029a9ca7c2576c4b192b5c303a5fce31f2e4e))
- Update actions/checkout action to v7 ([7b66a10](https://github.com/wielorzeczownik/pulse-layer/commit/7b66a1050917633f10ef20019566d5124e0b1502))
- Update taiki-e/install-action action to v2.82.0 (#143) ([1e50746](https://github.com/wielorzeczownik/pulse-layer/commit/1e5074697e2c56c4aadb55d2cd18fcc71f8aa3da))
- Update taiki-e/install-action action to v2.81.11 ([0235873](https://github.com/wielorzeczownik/pulse-layer/commit/02358738e642c24c4e5a82d89f844cc30da36b0b))

### Dependencies

- Update rust crate uuid to v1.23.4 (#152) ([af498ff](https://github.com/wielorzeczownik/pulse-layer/commit/af498ff681f00dba51bad26e679f7202027ef2e2))

## [0.2.9](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.8...v0.2.9) - 2026-06-22

### Bug Fixes

- Resolve eslint-plugin-unicorn v68 breaking changes ([d06937f](https://github.com/wielorzeczownik/pulse-layer/commit/d06937f00d388628a7da04ef424992187d90e162))

## [0.2.8](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.7...v0.2.8) - 2026-06-22

### Bug Fixes

- Resolve eslint-plugin-unicorn v68 breaking changes ([783cb2f](https://github.com/wielorzeczownik/pulse-layer/commit/783cb2fae52c91197d3026feed5d8338233463d6))
- Remove prevent-abbreviations ([597162e](https://github.com/wielorzeczownik/pulse-layer/commit/597162ec081b904c31b820e96576b38e4f14f85e))

### Build System

- Update dependency @types/node to v26 ([e414c13](https://github.com/wielorzeczownik/pulse-layer/commit/e414c139c3b0796a47be9890fb6952e71352eb62))
- Update dependency eslint-plugin-sonarjs to v4.1.0 (#138) ([9984a0d](https://github.com/wielorzeczownik/pulse-layer/commit/9984a0d7328be637ed746ed3fabf7d9bb9d7cead))
- Update dependency typescript-eslint to v8.61.1 (#136) ([335c897](https://github.com/wielorzeczownik/pulse-layer/commit/335c897e5aa087ac0ebd34ce28b7c40200c63d69))
- Update dependency eslint to v10.5.0 (#132) ([3fa29dc](https://github.com/wielorzeczownik/pulse-layer/commit/3fa29dce8e3dc892f61aba6a41b269b0adc9a830))
- Resolve audit advisories ([5d87b94](https://github.com/wielorzeczownik/pulse-layer/commit/5d87b94d66bda1ea48e31af1670b57d1a5a44c88))
- Update dependency eslint-plugin-unicorn to v65 ([8f1f0c7](https://github.com/wielorzeczownik/pulse-layer/commit/8f1f0c758cfcd34d025ba95a5c583f3cdf7f20a8))
- Update dependency @types/node to v25.9.3 (#130) ([04b3f9d](https://github.com/wielorzeczownik/pulse-layer/commit/04b3f9d97da653b2f3f627206eaa16db8b2efafb))
- Update dependency prettier to v3.8.4 (#127) ([18e8c49](https://github.com/wielorzeczownik/pulse-layer/commit/18e8c49aec5e1938c730c09e500f7b971909f5a7))

### CI/CD

- Update taiki-e/install-action action to v2.81.10 (#135) ([a6695cb](https://github.com/wielorzeczownik/pulse-layer/commit/a6695cbdfe417c67a81093491362dd74eeb1e0dd))
- Update taiki-e/install-action action to v2.81.9 (#133) ([81d1cf9](https://github.com/wielorzeczownik/pulse-layer/commit/81d1cf985d6c063ea6bdf1e927520d3ded374722))
- Update taiki-e/install-action action to v2.81.8 (#131) ([57aa06c](https://github.com/wielorzeczownik/pulse-layer/commit/57aa06cbff42ffffcc6c94c04b4198e3155c5ce1))
- Update taiki-e/install-action action to v2.81.7 (#129) ([426e27d](https://github.com/wielorzeczownik/pulse-layer/commit/426e27d412a09711efe6fc77f6ce8c04e69795ec))
- Update taiki-e/install-action action to v2.81.6 (#128) ([b62dc1e](https://github.com/wielorzeczownik/pulse-layer/commit/b62dc1e96d6fd150c90ca70995cb005d879340c3))

## [0.2.7](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.6...v0.2.7) - 2026-06-12

### Build System

- Update dependency typescript-eslint to v8.61.0 (#125) ([792c27f](https://github.com/wielorzeczownik/pulse-layer/commit/792c27fae648d14dec584f324cef80115ea83573))
- Update dependency stylelint to v17.13.0 (#121) ([1f99600](https://github.com/wielorzeczownik/pulse-layer/commit/1f99600f4bf54ff55da445069dea9177d2f76980))
- Update dependency @types/node to v25.9.2 (#118) ([ce8edbb](https://github.com/wielorzeczownik/pulse-layer/commit/ce8edbb3734139c88cdaf92533bda87b43b3e050))
- Update dependency typescript-eslint to v8.60.1 (#112) ([b921c7c](https://github.com/wielorzeczownik/pulse-layer/commit/b921c7c357324ce6f10a8cf206508bc39042818f))
- Update dependency vite to v8.0.16 (#110) ([b953d48](https://github.com/wielorzeczownik/pulse-layer/commit/b953d48123d1ce6a7e1b9d22e48fc03395bbbc09))
- Update dependency eslint to v10.4.1 (#105) ([f2a7c53](https://github.com/wielorzeczownik/pulse-layer/commit/f2a7c535588245c5edccc7b29ed120961aafe90f))

### CI/CD

- Update taiki-e/install-action action to v2.81.5 (#124) ([6cb2f89](https://github.com/wielorzeczownik/pulse-layer/commit/6cb2f89a92867fb3b3cd6abe2e6f8c7cb41514ae))
- Update taiki-e/install-action action to v2.81.3 (#122) ([7ab5179](https://github.com/wielorzeczownik/pulse-layer/commit/7ab51799cbe00165426b7fc3ee09f6e148a6e907))
- Update actions/checkout action to v6.0.3 (#120) ([330c2e6](https://github.com/wielorzeczownik/pulse-layer/commit/330c2e6ee0f78ced57948ebdf21ac9101d58bd70))
- Update taiki-e/install-action action to v2.81.2 (#119) ([9192724](https://github.com/wielorzeczownik/pulse-layer/commit/9192724b98e5594ca722d8440f5fbd767a639524))
- Update taiki-e/install-action action to v2.81.1 (#117) ([d3d67fd](https://github.com/wielorzeczownik/pulse-layer/commit/d3d67fd066a3a528d8eb0345623f426a7109940b))
- Update taiki-e/install-action action to v2.80.0 ([6d3d252](https://github.com/wielorzeczownik/pulse-layer/commit/6d3d2521c5f064f943fc0f9f035ef49adcfdb28a))
- Update taiki-e/install-action action to v2.79.15 ([4eba7bd](https://github.com/wielorzeczownik/pulse-layer/commit/4eba7bddc4a695fff2c3e60770773cbd9a11ec3e))
- Update taiki-e/install-action action to v2.79.14 ([58b8fb4](https://github.com/wielorzeczownik/pulse-layer/commit/58b8fb47992ccb39611d1dbdfee6fa5d2adc163a))
- Update taiki-e/install-action action to v2.79.13 ([6e21fc0](https://github.com/wielorzeczownik/pulse-layer/commit/6e21fc0a0946b11012d6f8325179faf196c4b36f))
- Update taiki-e/install-action action to v2.79.12 ([d99a727](https://github.com/wielorzeczownik/pulse-layer/commit/d99a72780bc2f9450702059484d4bfa4f9e3ee65))
- Update taiki-e/install-action action to v2.79.11 (#109) ([0639532](https://github.com/wielorzeczownik/pulse-layer/commit/0639532421d5e55da50f7c00ae89814e2a9d5deb))
- Update taiki-e/install-action action to v2.79.10 (#108) ([9722d7c](https://github.com/wielorzeczownik/pulse-layer/commit/9722d7c56f5f2aee60282090567b8111b0df2cd7))
- Update taiki-e/install-action action to v2.79.9 (#107) ([1f34594](https://github.com/wielorzeczownik/pulse-layer/commit/1f34594c3cf8002b13a5594aab9379e6ad2478b4))
- Update taiki-e/install-action action to v2.79.8 (#106) ([e69130b](https://github.com/wielorzeczownik/pulse-layer/commit/e69130bbb4fc6ab6a7233c4304400c50657591f1))
- Update renovate.json ([ab1bd1c](https://github.com/wielorzeczownik/pulse-layer/commit/ab1bd1c48a8fd83df571dfe5925c6515ddada92d))

### Dependencies

- Update rust crate uuid to v1.23.3 (#126) ([7e53587](https://github.com/wielorzeczownik/pulse-layer/commit/7e5358762507284c12b7ecc1c36d71dc9eb59923))

## [0.2.6](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.5...v0.2.6) - 2026-06-02

### Build System

- Update dependency typescript-eslint to v8.60.0 (#99) ([3d6bc10](https://github.com/wielorzeczownik/pulse-layer/commit/3d6bc10b982d3c40f747a4f3e6e0004e4b7316cc))

### CI/CD

- Update taiki-e/install-action action to v2.79.7 (#103) ([44b5d51](https://github.com/wielorzeczownik/pulse-layer/commit/44b5d51c9957e549d333bd1d0f313b0aea49cca5))
- Update taiki-e/install-action action to v2.79.6 (#102) ([1bb7bee](https://github.com/wielorzeczownik/pulse-layer/commit/1bb7bee0882ea01ee632f6170fc39df9ac33740a))
- Update taiki-e/install-action action to v2.79.5 (#101) ([6d1060e](https://github.com/wielorzeczownik/pulse-layer/commit/6d1060eb8bb9357013c57667cf38238a7b83d4f1))
- Update taiki-e/install-action action to v2.79.4 (#100) ([50862e2](https://github.com/wielorzeczownik/pulse-layer/commit/50862e2c7bc74684558a79938d68514cecaecf12))
- Update taiki-e/install-action action to v2.79.3 (#98) ([2d53dfc](https://github.com/wielorzeczownik/pulse-layer/commit/2d53dfcb2824bcb3152ceba85a44c2886118fec5))
- Update taiki-e/install-action action to v2.79.1 (#97) ([4deec94](https://github.com/wielorzeczownik/pulse-layer/commit/4deec94201089b958eed73ab0883e23da61a151c))

### Dependencies

- Update rust crate uuid to v1.23.2 (#104) ([8f8e6b7](https://github.com/wielorzeczownik/pulse-layer/commit/8f8e6b7ae363bbc9a573da23f858ced419b86cd3))

## [0.2.5](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.4...v0.2.5) - 2026-05-25

### Build System

- Update dependency vite to v8.0.14 (#94) ([3d53016](https://github.com/wielorzeczownik/pulse-layer/commit/3d530168394c819f556dbe8382eb68d780cafb57))
- Update dependency stylelint to v17.12.0 (#93) ([f999de1](https://github.com/wielorzeczownik/pulse-layer/commit/f999de1184a062a2c5cebf4e1030d76834f79343))
- Update dependency @types/node to v25.9.1 (#91) ([16e8df3](https://github.com/wielorzeczownik/pulse-layer/commit/16e8df3f60258776a87fd0fe1cd877103ca156e4))
- Update dependency typescript-eslint to v8.59.4 (#89) ([646970e](https://github.com/wielorzeczownik/pulse-layer/commit/646970eb51eb355e6de7d0d87fd5a3c4522f8a5f))
- Update dependency @types/node to v25.9.0 (#87) ([a014a2c](https://github.com/wielorzeczownik/pulse-layer/commit/a014a2cf2b8ea827d35042aa894113c2f9c59692))
- Update dependency eslint to v10.4.0 (#85) ([e212010](https://github.com/wielorzeczownik/pulse-layer/commit/e212010b22845525dfc70db42ba24dd5f569e72e))
- Resolve audit advisories ([49febb7](https://github.com/wielorzeczownik/pulse-layer/commit/49febb76226b4edf2c86c03aee58a6ac742d10d9))
- Update dependency @types/node to v25.8.0 (#82) ([d946aef](https://github.com/wielorzeczownik/pulse-layer/commit/d946aefb97c01a6955f9d785e81f9ef3cc433293))
- Update dependency vite to v8.0.13 (#80) ([752ae07](https://github.com/wielorzeczownik/pulse-layer/commit/752ae07de320a4b8d49a56f37b73a9514554d76b))
- Update dependency stylelint to v17.11.1 (#79) ([69c7f45](https://github.com/wielorzeczownik/pulse-layer/commit/69c7f451d3693e2edd0890d60667456bd65831fa))
- Update dependency @types/node to v25.7.0 (#76) ([2bf7393](https://github.com/wielorzeczownik/pulse-layer/commit/2bf739331a2013ac1d410f8017425cfe14d1b273))
- Update dependency typescript-eslint to v8.59.3 (#75) ([c0f924c](https://github.com/wielorzeczownik/pulse-layer/commit/c0f924c879ff35a295a136af76582443458c2e34))
- Update dependency vite to v8.0.12 (#74) ([d8b65c7](https://github.com/wielorzeczownik/pulse-layer/commit/d8b65c78536fa7f620dfb3729c0b98a13c04bc1b))
- Update dependency @types/node to v25.6.2 (#70) ([e6308c7](https://github.com/wielorzeczownik/pulse-layer/commit/e6308c7894ede7ee1a56b26bc46ac57ff5f173e4))

### CI/CD

- Update taiki-e/install-action action to v2.79.0 (#95) ([4b4938f](https://github.com/wielorzeczownik/pulse-layer/commit/4b4938f71373898f8aa655bae4212a43f2f2f13b))
- Update taiki-e/install-action action to v2.78.2 (#92) ([8bad92b](https://github.com/wielorzeczownik/pulse-layer/commit/8bad92be8d2993d695fe9f77b2b623297bfec8b4))
- Update taiki-e/install-action action to v2.78.1 (#90) ([f850811](https://github.com/wielorzeczownik/pulse-layer/commit/f850811516dce461885c6959fc158171545d0af9))
- Update taiki-e/install-action action to v2.78.0 (#88) ([cb1e172](https://github.com/wielorzeczownik/pulse-layer/commit/cb1e17207b55a95d77b774711ccdcd66414dc6f9))
- Update taiki-e/install-action action to v2.77.7 (#86) ([4d1fcf6](https://github.com/wielorzeczownik/pulse-layer/commit/4d1fcf6f2de58e623d5803bf2429b2cb247e401a))
- Update taiki-e/install-action action to v2.77.6 (#84) ([7324a1b](https://github.com/wielorzeczownik/pulse-layer/commit/7324a1bc64169931b09e26b36a63f154e07f626b))
- Update taiki-e/install-action action to v2.77.5 (#83) ([4338665](https://github.com/wielorzeczownik/pulse-layer/commit/4338665dc6d3c09b255fe30fd96ef656b825f092))
- Update taiki-e/install-action action to v2.77.4 (#81) ([192cc69](https://github.com/wielorzeczownik/pulse-layer/commit/192cc69a57cdc9446235e2aae2f8e8194e341b2a))
- Update taiki-e/install-action action to v2.77.3 (#78) ([a73a8f4](https://github.com/wielorzeczownik/pulse-layer/commit/a73a8f41f5af442af98f1eeb622e92f987661c9d))
- Update taiki-e/install-action action to v2.77.2 (#77) ([6debd6b](https://github.com/wielorzeczownik/pulse-layer/commit/6debd6bfef9d8fc50febf61db6dd53f0c27e42de))
- Update taiki-e/install-action action to v2.77.1 (#73) ([0fa88fa](https://github.com/wielorzeczownik/pulse-layer/commit/0fa88fa813dedc917ec11a807a68a4f331585b17))
- Update taiki-e/install-action action to v2.77.0 (#72) ([6c89e90](https://github.com/wielorzeczownik/pulse-layer/commit/6c89e909f4e00135f3862febb167959f870c1995))
- Update taiki-e/install-action action to v2.76.0 (#71) ([1c84800](https://github.com/wielorzeczownik/pulse-layer/commit/1c8480065d37dda46eef350e3684921fa2e96213))
- Update davidanson/markdownlint-cli2-action action to v23.2.0 ([ba9adf8](https://github.com/wielorzeczownik/pulse-layer/commit/ba9adf8712a7b26fe94d4d3e2ae333fd8eeaf92e))

### Dependencies

- Update rust crate serde_json to v1.0.150 (#96) ([92ff3b8](https://github.com/wielorzeczownik/pulse-layer/commit/92ff3b8b9acd89176afaea079dfd869a75e69c88))

## [0.2.4](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.3...v0.2.4) - 2026-05-10

### Build System

- Update dependency @types/node to v25.6.1 ([12ba398](https://github.com/wielorzeczownik/pulse-layer/commit/12ba3981ddb120e10f66daab7e1f7c5dfdf83525))
- Update dependency vite to v8.0.11 (#60) ([d82b124](https://github.com/wielorzeczownik/pulse-layer/commit/d82b1242f03c40ab2aef2cec84a0918304961b10))
- Update dependency jiti to v2.7.0 (#62) ([9fff00f](https://github.com/wielorzeczownik/pulse-layer/commit/9fff00f26495d7c0edee3950fa77bea063a840aa))
- Resolve audit advisories ([0e6496c](https://github.com/wielorzeczownik/pulse-layer/commit/0e6496c24bd14c4d1f06653e89d21abcde10329f))
- Update dependency stylelint to v17.11.0 (#63) ([6e67f63](https://github.com/wielorzeczownik/pulse-layer/commit/6e67f638b45f6e921992a9160de77bbff507b5fb))

### CI/CD

- Update taiki-e/install-action action to v2.75.30 (#69) ([d81c238](https://github.com/wielorzeczownik/pulse-layer/commit/d81c23862cdae4f9c760db1c630d6fcb51a0fb40))
- Update taiki-e/install-action action to v2.75.29 (#68) ([bc0176b](https://github.com/wielorzeczownik/pulse-layer/commit/bc0176bb2033bc6016f4202bee461c33a468e1d6))
- Update taiki-e/install-action action to v2.75.28 (#65) ([cee1882](https://github.com/wielorzeczownik/pulse-layer/commit/cee18825969adfe1f894352cea3d9a5a5721c50a))
- Update audit.yml ([bdc64b7](https://github.com/wielorzeczownik/pulse-layer/commit/bdc64b7e531c15c49741b5abbf810674f078189a))

### Dependencies

- Update rust crate tokio to v1.52.3 ([849c06d](https://github.com/wielorzeczownik/pulse-layer/commit/849c06d168f4c0319f9f612d604c0aca9a09e443))

## [0.2.3](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.2...v0.2.3) - 2026-05-08

### Documentation

- Improve contributing guide ([61e48c0](https://github.com/wielorzeczownik/pulse-layer/commit/61e48c09bcfb1740ae549262fa8e2034b7d97345))
- Improve contributing guide ([141c7db](https://github.com/wielorzeczownik/pulse-layer/commit/141c7dbb657dfc82a1ece1460daea98bcaed53da))
- Update pull_request_template.md ([43cb509](https://github.com/wielorzeczownik/pulse-layer/commit/43cb509ce6d9c871a4b9fc1b2546efbe460ea321))

### Build System

- Update dependency typescript-eslint to v8.59.2 (#59) ([9ffc0cc](https://github.com/wielorzeczownik/pulse-layer/commit/9ffc0cca382f50e32466125452324625acc1b6c1))
- Update dependency stylelint to v17.10.0 (#56) ([4a1dd77](https://github.com/wielorzeczownik/pulse-layer/commit/4a1dd77a79a621a9a94c1777f04d0ad0d94b61a3))
- Update dependency eslint to v10.3.0 (#52) ([36209f1](https://github.com/wielorzeczownik/pulse-layer/commit/36209f10c5cfbcbf047cf10ad9ee8093a95d0127))

### CI/CD

- Update taiki-e/install-action action to v2.75.27 (#58) ([05ff4c0](https://github.com/wielorzeczownik/pulse-layer/commit/05ff4c0a59286a5a3649e691db8cf2db6ab0c1f4))
- Update taiki-e/install-action action to v2.75.26 (#57) ([cc6ef68](https://github.com/wielorzeczownik/pulse-layer/commit/cc6ef680e920f76d3d3a54b7b71ac35e860393ea))
- Update davidanson/markdownlint-cli2-action action to v23.1.0 (#55) ([4b2727d](https://github.com/wielorzeczownik/pulse-layer/commit/4b2727df37aef19e1484e194bc3d29126c569e0c))
- Update taiki-e/install-action action to v2.75.25 (#54) ([e8029f7](https://github.com/wielorzeczownik/pulse-layer/commit/e8029f76b9c171c9c017173b68ff25f6d44466b5))
- Update taiki-e/install-action action to v2.75.24 (#53) ([3a77967](https://github.com/wielorzeczownik/pulse-layer/commit/3a7796700b7650acae4ec286e858d8574b995e0b))
- Remove persist-credentials to allow audit workflow to push ([0f99367](https://github.com/wielorzeczownik/pulse-layer/commit/0f993670f35e55b5511a13ca3a6f741414a259b4))
- Split validate into granular parallel jobs ([10dd1fc](https://github.com/wielorzeczownik/pulse-layer/commit/10dd1fcf23ea666c237e00f70bc5f09c23c09249))

### Dependencies

- Update rust crate tokio to v1.52.2 (#61) ([b4542ca](https://github.com/wielorzeczownik/pulse-layer/commit/b4542cacea5d15b6f8c0fe8574e5e779048b9349))

## [0.2.2](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.1...v0.2.2) - 2026-04-28

### Bug Fixes

- Format run_macos.sh for shfmt ([6f849bc](https://github.com/wielorzeczownik/pulse-layer/commit/6f849bc64ce3252fab80516d4aca96d8709ef727))

### Documentation

- Update contributing guidelines, PR template, and code of conduct ([489caef](https://github.com/wielorzeczownik/pulse-layer/commit/489caefbc0a141f78f829618dc96a3638be1252b))

### Styling

- Switch Prettier to single-quote style ([4722078](https://github.com/wielorzeczownik/pulse-layer/commit/4722078b346c39a82e0517b33c41f9c32a6fc5ea))

### Build System

- Add typecheck script and type stubs ([968499f](https://github.com/wielorzeczownik/pulse-layer/commit/968499f6d7ebc9b0f47de47273ba2c84dbafe98a))

### CI/CD

- Harden GitHub Actions security posture and pin action versions ([49fc343](https://github.com/wielorzeczownik/pulse-layer/commit/49fc3431efd7931517c664bf34ddfa846e228789))

### Miscellaneous

- Add markdownlint config and fix linting errors ([0d06440](https://github.com/wielorzeczownik/pulse-layer/commit/0d064409e2fa8a104aba5ad446223b92999021be))
- Extract release version bump to scripts/bump-version.sh ([b2687e4](https://github.com/wielorzeczownik/pulse-layer/commit/b2687e45128f86f9409b0decf13863efbb12ba74))

## [0.2.1](https://github.com/wielorzeczownik/pulse-layer/compare/v0.2.0...v0.2.1) - 2026-04-28

### Build System

- Update dependency typescript-eslint to v8.59.1 (#50) ([f7e8138](https://github.com/wielorzeczownik/pulse-layer/commit/f7e8138e2c446dc4ef6e0af02bc1c06759bcff98))
- Update dependency stylelint to v17.9.1 (#49) ([abdcb97](https://github.com/wielorzeczownik/pulse-layer/commit/abdcb9749a64dc52efa392923b4af56be524f0b4))
- Update dependency stylelint to v17.9.0 (#48) ([9a46333](https://github.com/wielorzeczownik/pulse-layer/commit/9a463338ef8cc967d289e3b1d1d31f9c94fa3124))
- Update dependency vite to v8.0.10 (#47) ([fc525e3](https://github.com/wielorzeczownik/pulse-layer/commit/fc525e34de96f402fb8ef60bcd07f8d897ffa104))
- Update dependency typescript-eslint to v8.59.0 (#46) ([104a2b3](https://github.com/wielorzeczownik/pulse-layer/commit/104a2b3a3dc6efde891c1bbe5afd80dd451d940e))
- Update dependency vite to v8.0.9 ([6610669](https://github.com/wielorzeczownik/pulse-layer/commit/6610669209d9e1ccb1e7f8e6977e12f49ea92dc6))

### Dependencies

- Update rust crate iced_aw to 0.14.0 (#51) ([987f69b](https://github.com/wielorzeczownik/pulse-layer/commit/987f69bbc3628ce71a75c1bb4c3d54434df4dbca))

## [0.2.0](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.26...v0.2.0) - 2026-04-19

### Features

- Add color picker ([87d11ee](https://github.com/wielorzeczownik/pulse-layer/commit/87d11eea5d9b104b71aa98dae39d11635e170c6f))

### Build System

- Update dependency vite-plugin-singlefile to v2.3.3 (#44) ([a17b929](https://github.com/wielorzeczownik/pulse-layer/commit/a17b929da1a40c87b7b034f09a80315d0c5c1e8d))
- Update dependency eslint to v10.2.1 (#43) ([94021d8](https://github.com/wielorzeczownik/pulse-layer/commit/94021d86dae7ba95d639f136a274588bf88b5e23))
- Update dependency typescript to v6.0.3 ([c80c2dd](https://github.com/wielorzeczownik/pulse-layer/commit/c80c2dd084d065d696349f07525d87e796a41d27))

## [0.1.26](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.25...v0.1.26) - 2026-04-17

### Dependencies

- Update rust crate tokio to v1.52.1 (#41) ([83b339c](https://github.com/wielorzeczownik/pulse-layer/commit/83b339ce1e8e4359c07d443d84a35005a9d0dadd))

## [0.1.25](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.24...v0.1.25) - 2026-04-16

### Build System

- Update dependency stylelint to v17.8.0 ([0f174ce](https://github.com/wielorzeczownik/pulse-layer/commit/0f174ce8a25b4d6f959fbe9b9ca9e38cd1349b55))
- Update dependency eslint-plugin-sonarjs to v4.0.3 (#38) ([c9aa06f](https://github.com/wielorzeczownik/pulse-layer/commit/c9aa06f77a441195fbbe77e51708df8444991481))
- Update dependency prettier to v3.8.3 (#37) ([544dba6](https://github.com/wielorzeczownik/pulse-layer/commit/544dba662c1a1d2b0015ab9e2666f7acf0528c9f))

### Dependencies

- Update rust crate uuid to v1.23.1 ([10d298f](https://github.com/wielorzeczownik/pulse-layer/commit/10d298f9462aeff39ddaed69f4e0da85a6bd5423))

## [0.1.24](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.23...v0.1.24) - 2026-04-15

### Dependencies

- Update rust crate tokio to v1.52.0 (#36) ([53196ff](https://github.com/wielorzeczownik/pulse-layer/commit/53196ffe6f18065fa43f3a4365813361ba8b7d5c))

## [0.1.23](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.22...v0.1.23) - 2026-04-14

### Build System

- Update dependency autoprefixer to v10.5.0 (#34) ([719bf63](https://github.com/wielorzeczownik/pulse-layer/commit/719bf6335c4c297718223384e66249234a0dac69))
- Update dependency typescript-eslint to v8.58.2 (#33) ([00fc87b](https://github.com/wielorzeczownik/pulse-layer/commit/00fc87b94c1894bd0808f836a5df517c01d1be5f))
- Update dependency stylelint to v17.7.0 (#32) ([18d9d5b](https://github.com/wielorzeczownik/pulse-layer/commit/18d9d5b3ea7b4fcd57b9b4c70e18080d4fa4f51a))
- Update dependency @types/node to v25.6.0 (#30) ([79c3b3e](https://github.com/wielorzeczownik/pulse-layer/commit/79c3b3e2fef78c2de285e6d90ac7a90fb96f6665))
- Update dependency prettier to v3.8.2 (#29) ([0c87143](https://github.com/wielorzeczownik/pulse-layer/commit/0c87143261bed3e74d24a9ad38fe63039d1bf6f6))
- Update dependency vite to v8.0.8 (#28) ([7146893](https://github.com/wielorzeczownik/pulse-layer/commit/714689380012e2b44e22720882ae0a9227605818))

### CI/CD

- Update softprops/action-gh-release action to v3 ([1ae9123](https://github.com/wielorzeczownik/pulse-layer/commit/1ae91232c830943e221420bcd59034ba15534759))

### Dependencies

- Update rust crate axum to v0.8.9 (#35) ([651c99f](https://github.com/wielorzeczownik/pulse-layer/commit/651c99f04b01cbfc11f788c8706080e89e3dfb4e))

## [0.1.22](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.21...v0.1.22) - 2026-04-08

### Build System

- Update dependency typescript-eslint to v8.58.1 ([3a18d7f](https://github.com/wielorzeczownik/pulse-layer/commit/3a18d7f867a92471d3f9bdb21fed78478d7fc31a))
- Update dependency vite to v8.0.7 ([fd9bce6](https://github.com/wielorzeczownik/pulse-layer/commit/fd9bce670be02c72f75e46b354dbf706d8277f3e))
- Update dependency vite to v8.0.6 ([a3aafb1](https://github.com/wielorzeczownik/pulse-layer/commit/a3aafb164ff87d8dfb211c01e74d5099713882d9))
- Update dependency eslint-plugin-simple-import-sort to v13 ([b1dc162](https://github.com/wielorzeczownik/pulse-layer/commit/b1dc162725d486877e7c7b3857c3975c074c159e))

### Dependencies

- Update rust crate tokio to v1.51.1 ([3d275d7](https://github.com/wielorzeczownik/pulse-layer/commit/3d275d7787354d0bbc935ad6adc1cb14dea6b6d7))

## [0.1.21](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.20...v0.1.21) - 2026-04-06

### Bug Fixes

- Move audit ignores to audit.toml ([4ce265d](https://github.com/wielorzeczownik/pulse-layer/commit/4ce265d6b166b938c37bb55f5eb0d8b9f05e5abb))

### Build System

- Update dependency vite to v8.0.5 ([68bdb50](https://github.com/wielorzeczownik/pulse-layer/commit/68bdb50aba004cba85b71e2cf9d29259ffa2f6b7))

## [0.1.20](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.19...v0.1.20) - 2026-04-04

### Documentation

- Remove dropped musl targets from download section ([808d4f8](https://github.com/wielorzeczownik/pulse-layer/commit/808d4f88508da7b2be60bf7d42f12916425d24aa))

### CI/CD

- Drop aarch64-linux target; remove from download docs ([0e9b93f](https://github.com/wielorzeczownik/pulse-layer/commit/0e9b93fad1a08eeb3ccb5abb415dcac692d67979))

### Dependencies

- Add package metadata to Cargo.toml ([892057f](https://github.com/wielorzeczownik/pulse-layer/commit/892057f5010908869edc059e9a8c5fbd053ae899))

## [0.1.19](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.18...v0.1.19) - 2026-04-04

### CI/CD

- Fix aarch64-linux cross-build and drop unsupported musl targets ([7bb4dc8](https://github.com/wielorzeczownik/pulse-layer/commit/7bb4dc89162e9d7c89c4d4336e61058d35521beb))

### Dependencies

- Add package metadata to Cargo.toml ([9182d1d](https://github.com/wielorzeczownik/pulse-layer/commit/9182d1d5310b7ba33a393aee62819bf4483ba700))

## [0.1.18](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.17...v0.1.18) - 2026-04-04

### Documentation

- Expand download section with new platform targets and fix dashes ([5b8b0f3](https://github.com/wielorzeczownik/pulse-layer/commit/5b8b0f3fffc07c3888491ff98f07bd08d841f9a0))

### CI/CD

- Add Linux ARM64/musl, Windows i686/ARM64 build targets ([0cd958b](https://github.com/wielorzeczownik/pulse-layer/commit/0cd958b5258317a999adab8bd4155b074f5d500c))
- Split js audit into prod/dev steps with separate commit messages ([c3c231a](https://github.com/wielorzeczownik/pulse-layer/commit/c3c231a47dd6f168af91e254c65bf08d6272e434))

### Dependencies

- Add package metadata to Cargo.toml ([a4006c8](https://github.com/wielorzeczownik/pulse-layer/commit/a4006c82fc779a10e7ddb44cc00993d0377852ed))

## [0.1.17](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.16...v0.1.17) - 2026-04-04

### Documentation

- Improve README with SEO improvements and add Polish translation ([8ccbc58](https://github.com/wielorzeczownik/pulse-layer/commit/8ccbc581f7956fab35b2bf833b9230aecaf5de55))

### Build System

- Update dependency eslint to v10.2.0 (#21) ([ce5c210](https://github.com/wielorzeczownik/pulse-layer/commit/ce5c210a0eee78cf323fcb926c27f70314f09c00))
- Switch Renovate to semantic commit types ([03ef88c](https://github.com/wielorzeczownik/pulse-layer/commit/03ef88c50bb8dd7228b2697aba67af54d8cf22b7))

### CI/CD

- Remove dead skip-release check and fix artifact names in release ([3bf1ab7](https://github.com/wielorzeczownik/pulse-layer/commit/3bf1ab7357fb7425c73eb87e443a788a5bff924c))
- Remove dead skip-release check and fix artifact names in release ([a0a1973](https://github.com/wielorzeczownik/pulse-layer/commit/a0a1973e33a06af274009bfebdddbac4e7a425cc))
- Rename cargo-check to validate and add missing checks ([1950a28](https://github.com/wielorzeczownik/pulse-layer/commit/1950a28220bf83986f0335591a47b600248c8baf))
- Add security audit workflow for Rust and JS ([11f76fb](https://github.com/wielorzeczownik/pulse-layer/commit/11f76fb7992aea8f7f8dd16d67cdb7e044d9d984))

### Dependencies

- Resolve JS audit advisories [skip ci] ([b5bc7b7](https://github.com/wielorzeczownik/pulse-layer/commit/b5bc7b748740c3c067bf1a436cfb79315a27f42d))
- Update dependency @types/node to v25.5.2 [skip release] (#19) ([e918c70](https://github.com/wielorzeczownik/pulse-layer/commit/e918c70652ec0da393e0049b28fff67caee1315b))

## [0.1.16](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.15...v0.1.16) - 2026-04-03

### CI/CD

- Add [skip release] support for devDependency updates ([a4de296](https://github.com/wielorzeczownik/pulse-layer/commit/a4de29639c24eddb26d68d2806077215048f1f19))

### Dependencies

- Update rust crate tokio to v1.51.0 (#20) ([c80762a](https://github.com/wielorzeczownik/pulse-layer/commit/c80762a28e0c174bb62e7357593db26386e9b4f1))
- Update dependency typescript to v6 [skip release] ([309064e](https://github.com/wielorzeczownik/pulse-layer/commit/309064e858bc3906f9795bed075cb7e4391c4e65))
- Update dependency typescript-eslint to v8.58.0 [skip release] ([e13ecf0](https://github.com/wielorzeczownik/pulse-layer/commit/e13ecf09a2d5698eb190bc0dcc1fbfdcf9c40980))
- Update dependency eslint-plugin-unicorn to v64 [skip release] ([b802b40](https://github.com/wielorzeczownik/pulse-layer/commit/b802b4036736f54d4f1ce40254675219fe008d2f))

## [0.1.15](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.14...v0.1.15) - 2026-03-27

### Dependencies

- Update rust crate uuid to v1.23.0 ([5365aea](https://github.com/wielorzeczownik/pulse-layer/commit/5365aea0ac14a4f6d80babe237af9d8defdcb129))

## [0.1.14](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.13...v0.1.14) - 2026-03-26

### Bug Fixes

- Add two-step heart rate startup to receive ([90af612](https://github.com/wielorzeczownik/pulse-layer/commit/90af612980bb73176a5393c93f0349abd71c3bcc))

### Documentation

- Add overlay checks to PR template and contributing guide ([d28cd2c](https://github.com/wielorzeczownik/pulse-layer/commit/d28cd2c321b3d5dd518c9ce4314bbc34019b88a5))

### Styling

- Apply eslint and stylelint fixes ([ee4e7f5](https://github.com/wielorzeczownik/pulse-layer/commit/ee4e7f515a6c42ed71cbaccd03293ca5ce11e7cf))

### CI/CD

- Add [skip release] support for devDependency updates ([9a22a91](https://github.com/wielorzeczownik/pulse-layer/commit/9a22a91aa8674977e2bf5984b78b0ba896c9c6d0))
- Add overlay format, lint, and build job ([015a61c](https://github.com/wielorzeczownik/pulse-layer/commit/015a61c5300db958ce32b01683563641d91d06c5))

### Miscellaneous

- Add eslint, prettier, and stylelint tooling ([a41d637](https://github.com/wielorzeczownik/pulse-layer/commit/a41d63720cb45664fe11aff33c7702af4986e020))

## [0.1.13](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.12...v0.1.13) - 2026-03-26

### Dependencies

- Update dependency vite to v8.0.3 ([861331d](https://github.com/wielorzeczownik/pulse-layer/commit/861331d10e399cbde02a64273784b8474b0f13af))

## [0.1.12](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.11...v0.1.12) - 2026-03-23

### Dependencies

- Update dependency typescript to v6 ([44d0f4f](https://github.com/wielorzeczownik/pulse-layer/commit/44d0f4fb0a87e00af88d329155e128c6b1b85445))

## [0.1.11](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.10...v0.1.11) - 2026-03-23

### Dependencies

- Update dependency vite to v8.0.2 ([0513a52](https://github.com/wielorzeczownik/pulse-layer/commit/0513a520c695e1ace92b692404c61765657089a5))
- Update endbug/add-and-commit action to v10 ([96a8f42](https://github.com/wielorzeczownik/pulse-layer/commit/96a8f42b920bf0ef6d8562061cbba02809e2ec24))

## [0.1.10](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.9...v0.1.10) - 2026-03-19

### Dependencies

- Update dependency vite to v8.0.1 ([efd0158](https://github.com/wielorzeczownik/pulse-layer/commit/efd0158b4d06aaac36a07373f8926d571dcf5e6e))

## [0.1.9](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.8...v0.1.9) - 2026-03-16

### Dependencies

- Update dependency vite to v8 ([fd4a1f9](https://github.com/wielorzeczownik/pulse-layer/commit/fd4a1f99dfe61ba6dd7808a98b19a5b3e932b5df))

## [0.1.8](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.7...v0.1.8) - 2026-03-16

### CI/CD

- Add Cargo cache to build-artifacts job in release workflow ([94ef20d](https://github.com/wielorzeczownik/pulse-layer/commit/94ef20d8be9e8a6f57e2b537ff5e639b643b9d9b))

### Dependencies

- Update dependency vite-plugin-singlefile to v2.3.2 (#9) ([b9535fb](https://github.com/wielorzeczownik/pulse-layer/commit/b9535fbd1bdfe03f0714670c7dc4915b5d6d24c4))

## [0.1.7](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.6...v0.1.7) - 2026-03-09

### Bug Fixes

- Resolve clippy warnings (while_let_loop, expect_fun_call, collapsible_if, overlapping_arm, needless_lifetimes, type_complexity) ([02056af](https://github.com/wielorzeczownik/pulse-layer/commit/02056af605158291f1143634a7d80caca768b129))

### Documentation

- Add CONTRIBUTING, SECURITY and CODE_OF_CONDUCT ([660a104](https://github.com/wielorzeczownik/pulse-layer/commit/660a104ac7beb88f76803ef45e598f369f8ccc8c))

### CI/CD

- Add Cargo cache to release workflow ([4b87fd8](https://github.com/wielorzeczownik/pulse-layer/commit/4b87fd82a892f0646bd5c7f05bb20a0179172c87))
- Add clippy, cargo-audit and Cargo cache to PR workflow ([61865a6](https://github.com/wielorzeczownik/pulse-layer/commit/61865a6a4f3908f3945e42e86af279cd8bb0f02d))

### Miscellaneous

- Add GitHub issue templates, PR template and CODEOWNERS ([417a164](https://github.com/wielorzeczownik/pulse-layer/commit/417a1640aa2eae4382444c36de228ae53fec6124))
- Set MSRV to 1.88 in Cargo.toml ([3a72172](https://github.com/wielorzeczownik/pulse-layer/commit/3a72172decec5ec59e85420ce1d8c921737675a0))

## [0.1.6](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.5...v0.1.6) - 2026-03-09

### Dependencies

- Update rust crate btleplug to 0.12.0 ([7671b07](https://github.com/wielorzeczownik/pulse-layer/commit/7671b0766863f7ffd542a33f2c22d1b343daf08a))

### Miscellaneous

- Add PR cargo check workflow ([9d6f68f](https://github.com/wielorzeczownik/pulse-layer/commit/9d6f68f71ae7fca6059cfb190de3a85fea611e32))

## [0.1.5](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.4...v0.1.5) - 2026-03-06

### Bug Fixes

- Remove whitespace control operators from changelog template ([4d864f1](https://github.com/wielorzeczownik/pulse-layer/commit/4d864f1c94e0c57510af8eef2a64a68d1ef8dc62))
- Fix empty commit descriptions in changelog template ([44ca798](https://github.com/wielorzeczownik/pulse-layer/commit/44ca798bbf28e90625a59963b6625e94d64c4cbc))
- Prevent git-cliff version downgrade and tag anchoring issues ([f3f6c78](https://github.com/wielorzeczownik/pulse-layer/commit/f3f6c780bdd79d8f67d0d54e21439563db20a296))

### Documentation

- Add MIT License to the project ([8c5df79](https://github.com/wielorzeczownik/pulse-layer/commit/8c5df79b25650a9f6c97837677b9d7bbc3d50c19))

### CI/CD

- Remove fallback patch bump in favor of git-cliff gate ([449aef9](https://github.com/wielorzeczownik/pulse-layer/commit/449aef96c7db1594082b01ec8303f77f454b870e))

### Dependencies

- Update rust crate tokio to v1.50.0 ([84471a5](https://github.com/wielorzeczownik/pulse-layer/commit/84471a50415ee7dbc2cdc6bf1da5b51421291416))
- Update rust crate uuid to v1.22.0 ([7d7284f](https://github.com/wielorzeczownik/pulse-layer/commit/7d7284f926e26900fd5d646382398fa39b1d9b55))
- Update rust crate uuid to v1.22.0 (#6) ([2d2604a](https://github.com/wielorzeczownik/pulse-layer/commit/2d2604adf7fe16a1dacdeb2c22788fb7dcc71656))

### Miscellaneous

- Group and annotate dependencies by category ([00fe204](https://github.com/wielorzeczownik/pulse-layer/commit/00fe204360736279ace461039d1607a0a084fafb))
- Improve changelog template and commit filtering ([73a299a](https://github.com/wielorzeczownik/pulse-layer/commit/73a299a2124211d7384a34886803bdd4eacafd06))

## [0.1.4](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.3...v0.1.4) - 2026-03-03

### Styling

- Reformat import statement in ble worker ([81ee567](https://github.com/wielorzeczownik/pulse-layer/commit/81ee567974d3714798b2ad587246ce1e14c76dcc))

## [0.1.3](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.2...v0.1.3) - 2026-03-03

### Bug Fixes

- Re-trigger heart rate measurement after idle gap ([a264194](https://github.com/wielorzeczownik/pulse-layer/commit/a2641947df8be01de24337401cd6693c2904a3a8))

### Miscellaneous

- Streamline changelog commit parsers ([5fc1f72](https://github.com/wielorzeczownik/pulse-layer/commit/5fc1f7248b2cb84f8a5600d11523e433832f2164))

## [0.1.2](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.1...v0.1.2) - 2026-03-03

### Miscellaneous

- Hide console window on Windows ([7f8dab5](https://github.com/wielorzeczownik/pulse-layer/commit/7f8dab54035ffa4fe40dd294ad7a7fac81afc656))

## [0.1.1](https://github.com/wielorzeczownik/pulse-layer/compare/v0.1.0...v0.1.1) - 2026-03-03

### Dependencies

- Update rust crate tokio to v1.50.0 ([41c1f28](https://github.com/wielorzeczownik/pulse-layer/commit/41c1f28c15d1b410bd911bcf55c3efba352322c1))
- Update actions/upload-artifact action to v7 ([76b38eb](https://github.com/wielorzeczownik/pulse-layer/commit/76b38ebab6c68948c22ee808ca1a266ca9c579e3))
- Update dependency node to v24 ([46e423f](https://github.com/wielorzeczownik/pulse-layer/commit/46e423fda53413553887219f21be7c226ab52d98))
- Update actions/download-artifact action to v8 ([e374053](https://github.com/wielorzeczownik/pulse-layer/commit/e374053ef9af934af91dace23200b25858094c45))
- Update actions/setup-node action to v6 ([32587dc](https://github.com/wielorzeczownik/pulse-layer/commit/32587dc5ef9227ac1eb49f2434d30dcd5e9f80e2))

## [0.1.0] - 2026-03-02

### Other

- Initial commit ([48eee31](https://github.com/wielorzeczownik/pulse-layer/commit/48eee315792579a7ddaee234cf442a65663eab55))

