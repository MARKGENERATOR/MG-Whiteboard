# Third-party notices — MG Whiteboard (Rust)

These notices accompany the Windows x64 release and source repository. They do not change or grant a license to MG Whiteboard itself. Each component retains its own applicable license. The verbatim texts in [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES/) must accompany the executable.

## Scope and reproducibility

The list is derived from the locked dependency graph for the exact release source and Windows GNU target (not every optional package in Cargo.lock):

    cargo tree --locked --target x86_64-pc-windows-gnu --edges normal,build
    cargo tree --locked --target x86_64-pc-windows-gnu --edges normal

**148 distinct versioned Cargo packages** are enabled (127 normal runtime candidates, 21 build-only / procedural-macro packages). All are included conservatively, including generated-code inputs. Linker dead-code elimination may remove some normal-path code; this is not a claim that every listed package contributes machine code to the EXE. Cargo metadata also resolves inactive optional packages (e.g., WGPU) that the active graph does not use; those are not presented as shipped in this Glow/OpenGL release.

Exact versions and license expressions come from official crates.io packages resolved with the committed lockfile. Verbatim notices are copied from those exact packages. When a package omitted its root license, supplementary notices were obtained from the exact upstream Git revision recorded in the archive or (for the winapi import-library package) the same upstream project license plus original package source copyright header; provenance is included in each relevant component folder.

## Embedded fonts supplied by epaint_default_fonts 0.29.1

The egui default-font feature embeds four font files in the executable. Their font-specific licenses are independent of the crate code license. Exact license texts and actual TTF copyright metadata are in [font notices](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/fonts/).

| Embedded font | Copyright / origin | License document |
|---|---|---|
| Hack-Regular.ttf | Source Foundry Authors (2018), Bitstream Inc. (2003); DejaVu contributions public domain | [Hack MIT + Bitstream Vera](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/fonts/Hack-Regular.txt) |
| NotoEmoji-Regular.ttf | Google Inc. (2013) | [SIL Open Font License 1.1](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/fonts/OFL.txt) |
| Ubuntu-Light.ttf | Canonical Ltd. (2011); Dalton Maag Ltd. | [Ubuntu Font Licence 1.0](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/fonts/UFL.txt) |
| emoji-icon-font.ttf | John Slegers (2014) | [MIT](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/fonts/emoji-icon-font-mit-license.txt) |

Fonts remain under their own licenses as embedded parts of the larger app. Separate fonts bundled directly under assets/fonts have their own notice files.

## Native toolchain runtime notices

- [Rust 1.101.0 standard library copyright report](THIRD_PARTY_LICENSES/toolchain/rust-1.101.0/COPYRIGHT-library.html): official Rust distribution, rustc commit 4fe83d837 dated 2026-12-22. Includes standard library and third-party copyright/license notices. The upstream report intentionally covers more platforms and build components than this single executable.
- [Rust MIT, Apache-2.0, Unicode-3.0 and LLVM exception texts](THIRD_PARTY_LICENSES/toolchain/rust-1.101.0/) from that release.
- [LLVM MinGW 20250417 license](THIRD_PARTY_LICENSES/toolchain/llvm-mingw-20250417/LICENSE.TXT): exact official llvm-mingw-20250417-ucrt-ubuntu-22.04-x86_64 toolchain. Compiler runtime / LLVM libunwind licenses are Apache 2.0 with LLVM exceptions, with further notices in the bundled text.
- [MinGW-w64 runtime redistribution notices](THIRD_PARTY_LICENSES/toolchain/llvm-mingw-20250417/COPYING.MinGW-w64-runtime.txt): exact x86_64 runtime license directory, including specific upstream third-party notices (e.g. Wine-derived headers/IDL). The accompanying COPYING texts are included conservatively. No MinGW compiler tools themselves are shipped.
- Windows-provided UCRT, Win32, OpenGL and other operating-system DLLs are operating-system runtime imports, not bundled copies. These notices do not license Microsoft system files.

## Cargo crate notices

Runtime = enabled normal Rust dependency path, included conservatively. Build = build dependency or procedural macro path, included for reproducibility and generated portions. License expressions are as declared upstream.

| Package | Version | Scope | Upstream license expression | Notices |
|---|---|---|---|---|
| [ab_glyph](https://crates.io/crates/ab_glyph/0.2.33) | 0.2.33 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/ab_glyph-0.2.33/) |
| [ab_glyph_rasterizer](https://crates.io/crates/ab_glyph_rasterizer/0.1.10) | 0.1.10 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/ab_glyph_rasterizer-0.1.10/) |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | runtime | 0BSD OR MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/adler2-2.0.1/) |
| [ahash](https://crates.io/crates/ahash/0.8.17) | 0.8.17 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/ahash-0.8.17/) |
| [arboard](https://crates.io/crates/arboard/3.7.0) | 3.7.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/arboard-3.7.0/) |
| [arrayref](https://crates.io/crates/arrayref/0.3.9) | 0.3.9 | runtime | BSD-2-Clause | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/arrayref-0.3.9/) |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/arrayvec-0.7.9/) |
| [autocfg](https://crates.io/crates/autocfg/1.5.2) | 1.5.2 | build | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/autocfg-1.5.2/) |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/base64-0.22.1/) |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | runtime | MIT/Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/bitflags-1.3.2/) |
| [bitflags](https://crates.io/crates/bitflags/2.13.3) | 2.13.3 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/bitflags-2.13.3/) |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.4) | 3.20.4 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/bumpalo-3.20.4/) |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | runtime | Zlib OR Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/bytemuck-1.25.2/) |
| [bytemuck_derive](https://crates.io/crates/bytemuck_derive/1.12.1) | 1.12.1 | build | Zlib OR Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/bytemuck_derive-1.12.1/) |
| [byteorder-lite](https://crates.io/crates/byteorder-lite/0.1.0) | 0.1.0 | runtime | Unlicense OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/byteorder-lite-0.1.0/) |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/cfg-if-1.0.5/) |
| [cfg_aliases](https://crates.io/crates/cfg_aliases/0.2.2) | 0.2.2 | build | MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/cfg_aliases-0.2.2/) |
| [clipboard-win](https://crates.io/crates/clipboard-win/5.5.1) | 5.5.1 | runtime | BSL-1.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/clipboard-win-5.5.1/) |
| [color_quant](https://crates.io/crates/color_quant/1.1.0) | 1.1.0 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/color_quant-1.1.0/) |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.6) | 1.5.6 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/crc32fast-1.5.6/) |
| [cursor-icon](https://crates.io/crates/cursor-icon/1.2.0) | 1.2.0 | runtime | MIT OR Apache-2.0 OR Zlib | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/cursor-icon-1.2.0/) |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/displaydoc-0.2.7/) |
| [document-features](https://crates.io/crates/document-features/0.2.12) | 0.2.12 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/document-features-0.2.12/) |
| [dpi](https://crates.io/crates/dpi/0.1.2) | 0.1.2 | runtime | Apache-2.0 AND MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/dpi-0.1.2/) |
| [ecolor](https://crates.io/crates/ecolor/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/ecolor-0.29.1/) |
| [eframe](https://crates.io/crates/eframe/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/eframe-0.29.1/) |
| [egui](https://crates.io/crates/egui/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/egui-0.29.1/) |
| [egui-winit](https://crates.io/crates/egui-winit/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/egui-winit-0.29.1/) |
| [egui_glow](https://crates.io/crates/egui_glow/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/egui_glow-0.29.1/) |
| [emath](https://crates.io/crates/emath/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/emath-0.29.1/) |
| [epaint](https://crates.io/crates/epaint/0.29.1) | 0.29.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/epaint-0.29.1/) |
| [epaint_default_fonts](https://crates.io/crates/epaint_default_fonts/0.29.1) | 0.29.1 | runtime | (MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0 | [8 notice file(s)](THIRD_PARTY_LICENSES/crates/epaint_default_fonts-0.29.1/) |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | runtime | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/equivalent-1.0.3/) |
| [error-code](https://crates.io/crates/error-code/3.4.1) | 3.4.1 | runtime | BSL-1.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/error-code-3.4.1/) |
| [fax](https://crates.io/crates/fax/0.2.7) | 0.2.7 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/fax-0.2.7/) |
| [fdeflate](https://crates.io/crates/fdeflate/0.3.7) | 0.3.7 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/fdeflate-0.3.7/) |
| [flate2](https://crates.io/crates/flate2/1.2.0) | 1.2.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/flate2-1.2.0/) |
| [fontdb](https://crates.io/crates/fontdb/0.16.2) | 0.16.2 | runtime | MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/fontdb-0.16.2/) |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.3) | 1.2.3 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/form_urlencoded-1.2.3/) |
| [gif](https://crates.io/crates/gif/0.14.2) | 0.14.2 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/gif-0.14.2/) |
| [gl_generator](https://crates.io/crates/gl_generator/0.14.0) | 0.14.0 | build | Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/gl_generator-0.14.0/) |
| [glow](https://crates.io/crates/glow/0.14.2) | 0.14.2 | runtime | MIT OR Apache-2.0 OR Zlib | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/glow-0.14.2/) |
| [glutin](https://crates.io/crates/glutin/0.32.3) | 0.32.3 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/glutin-0.32.3/) |
| [glutin-winit](https://crates.io/crates/glutin-winit/0.5.0) | 0.5.0 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/glutin-winit-0.5.0/) |
| [glutin_egl_sys](https://crates.io/crates/glutin_egl_sys/0.7.1) | 0.7.1 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/glutin_egl_sys-0.7.1/) |
| [glutin_wgl_sys](https://crates.io/crates/glutin_wgl_sys/0.6.1) | 0.6.1 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/glutin_wgl_sys-0.6.1/) |
| [half](https://crates.io/crates/half/2.7.1) | 2.7.1 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/half-2.7.1/) |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/hashbrown-0.17.2/) |
| [icu_collections](https://crates.io/crates/icu_collections/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_collections-2.4.0/) |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_locale_core-2.4.0/) |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_normalizer-2.4.0/) |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_normalizer_data-2.4.0/) |
| [icu_properties](https://crates.io/crates/icu_properties/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_properties-2.4.0/) |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_properties_data-2.4.0/) |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/icu_provider-2.4.0/) |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/idna-1.1.0/) |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | runtime | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/idna_adapter-1.2.2/) |
| [image](https://crates.io/crates/image/0.25.10) | 0.25.10 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/image-0.25.10/) |
| [image-webp](https://crates.io/crates/image-webp/0.2.5) | 0.2.5 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/image-webp-0.2.5/) |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | runtime | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/indexmap-2.15.0/) |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/itoa-1.0.19/) |
| [khronos_api](https://crates.io/crates/khronos_api/3.1.0) | 3.1.0 | build | Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/khronos_api-3.1.0/) |
| [libloading](https://crates.io/crates/libloading/0.8.9) | 0.8.9 | runtime | ISC | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/libloading-0.8.9/) |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/litemap-0.8.3/) |
| [litrs](https://crates.io/crates/litrs/1.1.0) | 1.1.0 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/litrs-1.1.0/) |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/lock_api-0.4.14/) |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/log-0.4.35/) |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | runtime | Unlicense OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/memchr-2.8.4/) |
| [memmap2](https://crates.io/crates/memmap2/0.9.12) | 0.9.12 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/memmap2-0.9.12/) |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/memoffset-0.9.1/) |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.8.9) | 0.8.9 | runtime | MIT OR Zlib OR Apache-2.0 | [4 notice file(s)](THIRD_PARTY_LICENSES/crates/miniz_oxide-0.8.9/) |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | runtime | MIT OR Zlib OR Apache-2.0 | [4 notice file(s)](THIRD_PARTY_LICENSES/crates/miniz_oxide-0.9.1/) |
| [moxcms](https://crates.io/crates/moxcms/0.8.2) | 0.8.2 | runtime | BSD-3-Clause OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/moxcms-0.8.2/) |
| [nohash-hasher](https://crates.io/crates/nohash-hasher/0.2.0) | 0.2.0 | runtime | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/nohash-hasher-0.2.0/) |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/num-traits-0.2.19/) |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/once_cell-1.21.4/) |
| [owned_ttf_parser](https://crates.io/crates/owned_ttf_parser/0.25.3) | 0.25.3 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/owned_ttf_parser-0.25.3/) |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/parking_lot-0.12.5/) |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/parking_lot_core-0.9.12/) |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/percent-encoding-2.3.2/) |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | runtime | Apache-2.0 OR MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/pin-project-lite-0.2.19/) |
| [png](https://crates.io/crates/png/0.17.16) | 0.17.16 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/png-0.17.16/) |
| [png](https://crates.io/crates/png/0.18.1) | 0.18.1 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/png-0.18.1/) |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/potential_utf-0.1.6/) |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.113) | 1.0.113 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/proc-macro2-1.0.113/) |
| [pxfm](https://crates.io/crates/pxfm/0.2.5) | 0.2.5 | runtime | BSD-3-Clause OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/pxfm-0.2.5/) |
| [quick-error](https://crates.io/crates/quick-error/2.0.1) | 2.0.1 | runtime | MIT/Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/quick-error-2.0.1/) |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/quote-1.0.47/) |
| [raw-window-handle](https://crates.io/crates/raw-window-handle/0.6.2) | 0.6.2 | runtime | MIT OR Apache-2.0 OR Zlib | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/raw-window-handle-0.6.2/) |
| [rfd](https://crates.io/crates/rfd/0.15.4) | 0.15.4 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/rfd-0.15.4/) |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/scopeguard-1.2.0/) |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/serde-1.0.230/) |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/serde_core-1.0.230/) |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/serde_derive-1.0.230/) |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/serde_json-1.0.157/) |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/simd-adler32-0.3.10/) |
| [slotmap](https://crates.io/crates/slotmap/1.1.1) | 1.1.1 | runtime | Zlib | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/slotmap-1.1.1/) |
| [smallvec](https://crates.io/crates/smallvec/1.16.7) | 1.16.7 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/smallvec-1.16.7/) |
| [smol_str](https://crates.io/crates/smol_str/0.2.2) | 0.2.2 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/smol_str-0.2.2/) |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/stable_deref_trait-1.2.1/) |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/static_assertions-1.1.0/) |
| [strict-num](https://crates.io/crates/strict-num/0.1.1) | 0.1.1 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/strict-num-0.1.1/) |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/syn-2.0.119/) |
| [syn](https://crates.io/crates/syn/3.0.12) | 3.0.12 | build | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/syn-3.0.12/) |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | build | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/synstructure-0.14.0/) |
| [tiff](https://crates.io/crates/tiff/0.11.3) | 0.11.3 | runtime | MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/tiff-0.11.3/) |
| [tiny-skia](https://crates.io/crates/tiny-skia/0.11.4) | 0.11.4 | runtime | BSD-3-Clause | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/tiny-skia-0.11.4/) |
| [tiny-skia-path](https://crates.io/crates/tiny-skia-path/0.11.4) | 0.11.4 | runtime | BSD-3-Clause | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/tiny-skia-path-0.11.4/) |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/tinystr-0.8.5/) |
| [tinyvec](https://crates.io/crates/tinyvec/1.13.3) | 1.13.3 | runtime | Zlib OR Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/tinyvec-1.13.3/) |
| [tracing](https://crates.io/crates/tracing/0.1.45) | 0.1.45 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/tracing-0.1.45/) |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.37) | 0.1.37 | runtime | MIT | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/tracing-core-0.1.37/) |
| [ttf-parser](https://crates.io/crates/ttf-parser/0.20.0) | 0.20.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/ttf-parser-0.20.0/) |
| [ttf-parser](https://crates.io/crates/ttf-parser/0.25.1) | 0.25.1 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/ttf-parser-0.25.1/) |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | build | (MIT OR Apache-2.0) AND Unicode-3.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/unicode-ident-1.0.27/) |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.14.0) | 1.14.0 | runtime | MIT OR Apache-2.0 | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/unicode-segmentation-1.14.0/) |
| [url](https://crates.io/crates/url/2.5.9) | 2.5.9 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/url-2.5.9/) |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | runtime | Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/utf8_iter-1.1.0/) |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | runtime | Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/utf_types-1.0.0/) |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | build | MIT/Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/version_check-0.9.5/) |
| [web-time](https://crates.io/crates/web-time/1.1.0) | 1.1.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/web-time-1.1.0/) |
| [webbrowser](https://crates.io/crates/webbrowser/1.2.9) | 1.2.9 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/webbrowser-1.2.9/) |
| [weezl](https://crates.io/crates/weezl/0.1.12) | 0.1.12 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/weezl-0.1.12/) |
| [winapi](https://crates.io/crates/winapi/0.3.9) | 0.3.9 | runtime | MIT/Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/winapi-0.3.9/) |
| [winapi-x86_64-pc-windows-gnu](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | 0.4.0 | runtime | MIT/Apache-2.0 | [4 notice file(s)](THIRD_PARTY_LICENSES/crates/winapi-x86_64-pc-windows-gnu-0.4.0/) |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows-link-0.2.1/) |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows-sys-0.52.0/) |
| [windows-sys](https://crates.io/crates/windows-sys/0.59.0) | 0.59.0 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows-sys-0.59.0/) |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows-sys-0.61.2/) |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows-targets-0.52.6/) |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | 0.52.6 | runtime | MIT OR Apache-2.0 | [2 notice file(s)](THIRD_PARTY_LICENSES/crates/windows_x86_64_gnu-0.52.6/) |
| [winit](https://crates.io/crates/winit/0.30.13) | 0.30.13 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/winit-0.30.13/) |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/writeable-0.6.4/) |
| [xml-rs](https://crates.io/crates/xml-rs/0.8.29) | 0.8.29 | build | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/xml-rs-0.8.29/) |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/yoke-0.8.4/) |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | build | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/yoke-derive-0.8.4/) |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | runtime | BSD-2-Clause OR Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/zerocopy-0.8.66/) |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | build | BSD-2-Clause OR Apache-2.0 OR MIT | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/zerocopy-derive-0.8.66/) |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zerofrom-0.1.8/) |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | build | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zerofrom-derive-0.1.8/) |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zerotrie-0.2.5/) |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | runtime | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zerovec-0.11.9/) |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | build | Unicode-3.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zerovec-derive-0.11.7/) |
| [zip](https://crates.io/crates/zip/2.6.1) | 2.6.1 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zip-2.6.1/) |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | runtime | MIT | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zmij-1.0.23/) |
| [zopfli](https://crates.io/crates/zopfli/0.8.4) | 0.8.4 | runtime | Apache-2.0 | [1 notice file(s)](THIRD_PARTY_LICENSES/crates/zopfli-0.8.4/) |
| [zune-core](https://crates.io/crates/zune-core/0.5.6) | 0.5.6 | runtime | MIT OR Apache-2.0 OR Zlib | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/zune-core-0.5.6/) |
| [zune-jpeg](https://crates.io/crates/zune-jpeg/0.5.19) | 0.5.19 | runtime | MIT OR Apache-2.0 OR Zlib | [3 notice file(s)](THIRD_PARTY_LICENSES/crates/zune-jpeg-0.5.19/) |

## Distribution instructions

Keep this index and the complete THIRD_PARTY_LICENSES directory alongside the executable in every release archive and in the source repository; preserve the direct asset-font notices separately. Recreate this inventory whenever Cargo.lock, features, target, or toolchain changes.
