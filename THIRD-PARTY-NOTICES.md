# Third-party notices / Fremde Komponenten

**English:** HA Companion Desktop includes the following third-party components in the Windows installer and the Linux packages. All licenses are compatible with the Apache-2.0 license.

**Deutsch:** HA Companion Desktop enthält im Windows-Installer und in den Linux-Paketen die folgenden fremden Komponenten. Alle Lizenzen sind mit der Apache-2.0-Lizenz vereinbar.

The list covers the app and the light quick panel (`hacd-light-panel`). It is generated from `cargo tree -e normal` (for `x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`) and `package-lock.json`. The license column is the SPDX expression the crate declares; where it offers a choice (`OR`), the project uses the permissive option. The full license text of each component is in its source repository. Copyright holders are named there, too.

Die Liste umfasst die App und den leichten Schnellzugriff (`hacd-light-panel`). Sie stammt aus `cargo tree -e normal` (für `x86_64-pc-windows-msvc` und `x86_64-unknown-linux-gnu`) und `package-lock.json`. Die Lizenzspalte ist der SPDX-Ausdruck, den die Komponente angibt; bei einer Auswahl (`OR`) nutzt das Projekt die freizügige Option. Den vollständigen Lizenztext und die Urheber nennt jeweils das Quell-Repository.

## JavaScript (UI)

| Component | Version | License | Source |
|---|---|---|---|
| @mdi/js | 7.4.47 | Apache-2.0 | https://github.com/Templarian/MaterialDesign-JS |
| Material Design Icons font (light panel) | 7.4.47 | Apache-2.0 | https://github.com/Templarian/MaterialDesign-Webfont |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| svelte (compiled into the UI) | 5.60.2 | MIT | https://github.com/sveltejs/svelte |
| @sveltejs/kit (compiled into the UI) | 2.70.4 | MIT | https://github.com/sveltejs/kit |

## Rust crates

| Crate | Version | License | Source |
|---|---|---|---|
| accesskit | 0.25.2 | MIT OR Apache-2.0 | <https://github.com/AccessKit/accesskit> |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | <https://github.com/oyvindln/adler2> |
| ahash | 0.8.16 | MIT OR Apache-2.0 | <https://github.com/tkaitchuck/ahash> |
| aho-corasick | 1.1.5 | Unlicense OR MIT | <https://github.com/BurntSushi/aho-corasick> |
| alloc-no-stdlib | 3.0.0 | BSD-3-Clause | <https://github.com/dropbox/rust-alloc-no-stdlib> |
| alloc-stdlib | 0.3.0 | BSD-3-Clause | <https://github.com/dropbox/rust-alloc-no-stdlib> |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | <https://github.com/dtolnay/anyhow> |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | <https://github.com/bluss/arrayvec> |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | <https://github.com/psychon/as-raw-xcb-connection> |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | <https://github.com/smol-rs/async-broadcast> |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-channel> |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-executor> |
| async-io | 2.6.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-io> |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-lock> |
| async-process | 2.6.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-process> |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | <https://github.com/dcchut/async-recursion> |
| async-signal | 0.2.15 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-signal> |
| async-task | 4.8.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/async-task> |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | <https://github.com/dtolnay/async-trait> |
| atk | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| atk-sys | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | <https://github.com/smol-rs/atomic-waker> |
| auto-launch | 0.6.1 | MIT | <https://github.com/zzzgydi/auto-launch.git> |
| base64 | 0.22.1 | MIT OR Apache-2.0 | <https://github.com/marshallpierce/rust-base64> |
| base64 | 0.23.1 | MIT OR Apache-2.0 | <https://github.com/marshallpierce/rust-base64> |
| bit-set | 0.11.1 | Apache-2.0 OR MIT | <https://github.com/contain-rs/bit-vec> |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT | <https://github.com/contain-rs/bit-vec> |
| bitflags | 1.3.2 | MIT/Apache-2.0 | <https://github.com/bitflags/bitflags> |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | <https://github.com/bitflags/bitflags> |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/utils> |
| blocking | 1.7.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/blocking> |
| brotli | 9.1.5 | BSD-3-Clause AND MIT | <https://github.com/dropbox/rust-brotli> |
| brotli-decompressor | 6.4.2 | BSD-3-Clause/MIT | <https://github.com/dropbox/rust-brotli-decompressor> |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | <https://github.com/Lokathor/bytemuck> |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | <https://github.com/Lokathor/bytemuck> |
| byteorder | 1.5.1 | Unlicense OR MIT | <https://github.com/BurntSushi/byteorder> |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | <https://github.com/image-rs/byteorder-lite> |
| bytes | 1.12.2 | MIT | <https://github.com/tokio-rs/bytes> |
| cairo-rs | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| cairo-sys-rs | 0.22.9 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| calloop | 0.13.0 | MIT | <https://github.com/Smithay/calloop> |
| calloop-wayland-source | 0.3.0 | MIT | <https://github.com/smithay/calloop-wayland-source> |
| camino | 1.2.6 | MIT OR Apache-2.0 | <https://github.com/camino-rs/camino> |
| cargo-platform | 0.3.3 | MIT OR Apache-2.0 | <https://github.com/rust-lang/cargo> |
| cargo_metadata | 0.23.1 | MIT | <https://github.com/oli-obk/cargo_metadata> |
| cfb | 0.14.0 | MIT | <https://github.com/mdsteele/rust-cfb> |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | <https://github.com/rust-lang/cfg-if> |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/stream-ciphers> |
| color | 0.3.3 | Apache-2.0 OR MIT | <https://github.com/linebender/color> |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/concurrent-queue> |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | <https://github.com/RustCrypto/formats> |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | <https://codeberg.org/cesarb/constant_time_eq> |
| cookie | 0.18.3 | MIT OR Apache-2.0 | <https://github.com/SergioBenitez/cookie-rs> |
| core_detect | 1.0.0 | MIT/Apache-2.0 | <https://github.com/thomcc/core_detect> |
| cpal | 0.18.2 | Apache-2.0 | <https://github.com/RustAudio/cpal> |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/utils> |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | <https://github.com/srijs/rust-crc32fast> |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | <https://github.com/crossbeam-rs/crossbeam> |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | <https://github.com/crossbeam-rs/crossbeam> |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/traits> |
| cssparser | 0.38.0 | MPL-2.0 | <https://github.com/servo/rust-cssparser> |
| cssparser-macros | 0.7.1 | MPL-2.0 | <https://github.com/servo/rust-cssparser> |
| ctor | 1.0.14 | Apache-2.0 OR MIT | <https://github.com/mmastrac/linktime> |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | <https://github.com/rust-windowing/cursor-icon> |
| darling | 0.24.1 | MIT | <https://github.com/TedDriggs/darling> |
| darling_core | 0.24.1 | MIT | <https://github.com/TedDriggs/darling> |
| darling_macro | 0.24.1 | MIT | <https://github.com/TedDriggs/darling> |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | <https://github.com/rustaudio/sample.git> |
| data-encoding | 2.11.1 | MIT | <https://github.com/ia0/data-encoding> |
| dbus | 0.9.12 | Apache-2.0/MIT | <https://github.com/diwic/dbus-rs> |
| dbus-secret-service | 4.2.0 | MIT OR Apache-2.0 | <https://github.com/open-source-cooperative/dbus-secret-service.git> |
| deranged | 0.5.9 | MIT OR Apache-2.0 | <https://github.com/jhpratt/deranged> |
| derive_more | 2.1.1 | MIT | <https://github.com/JelteF/derive_more> |
| derive_more-impl | 2.1.1 | MIT | <https://github.com/JelteF/derive_more> |
| digest | 0.11.3 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/traits> |
| dirs | 6.0.0 | MIT OR Apache-2.0 | <https://github.com/soc/dirs-rs> |
| dirs | 7.0.0 | MIT OR Apache-2.0 | <https://codeberg.org/dirs/dirs-rs> |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | <https://github.com/dirs-dev/dirs-sys-rs> |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | <https://github.com/yaahc/displaydoc> |
| dlib | 0.5.3 | MIT | <https://github.com/elinorbgr/dlib> |
| dlopen2 | 0.8.2 | MIT | <https://github.com/OpenByteDev/dlopen2> |
| dlopen2_derive | 0.4.3 | MIT | <https://github.com/OpenByteDev/dlopen2> |
| document-features | 0.2.12 | MIT OR Apache-2.0 | <https://github.com/slint-ui/document-features> |
| dom_query | 0.30.0 | MIT | <https://github.com/niklak/dom_query> |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | <https://github.com/marcianx/downcast-rs> |
| dpi | 0.1.2 | Apache-2.0 AND MIT | <https://github.com/rust-windowing/winit> |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | <https://github.com/dtolnay/dtoa> |
| dtoa-short | 0.3.5 | MPL-2.0 | <https://github.com/upsuper/dtoa-short> |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | <https://gitlab.com/kornelski/dunce> |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | <https://github.com/dtolnay/dyn-clone> |
| ecolor | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui> |
| eframe | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui/tree/main/crates/eframe> |
| egui | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui> |
| egui-winit | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui/tree/main/crates/egui-winit> |
| egui_glow | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui/tree/main/crates/egui_glow> |
| either | 1.19.0 | MIT OR Apache-2.0 | <https://github.com/rayon-rs/either> |
| emath | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui/tree/main/crates/emath> |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | <https://github.com/hsivonen/encoding_rs> |
| endi | 1.1.1 | MIT | <https://github.com/zeenix/endi> |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | <https://github.com/meithecatte/enumflags2> |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | <https://github.com/meithecatte/enumflags2> |
| epaint | 0.38.0 | MIT OR Apache-2.0 | <https://github.com/emilk/egui/tree/main/crates/epaint> |
| epaint_default_fonts | 0.38.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | <https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts> |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | <https://github.com/indexmap-rs/equivalent> |
| erased-serde | 0.4.11 | MIT OR Apache-2.0 | <https://github.com/dtolnay/erased-serde> |
| errno | 0.3.15 | MIT OR Apache-2.0 | <https://github.com/lambda-fairy/rust-errno> |
| euclid | 0.22.14 | MIT OR Apache-2.0 | <https://github.com/servo/euclid> |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | <https://github.com/smol-rs/event-listener> |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | <https://github.com/smol-rs/event-listener-strategy> |
| extended | 0.1.0 | MIT | <https://github.com/depp/extended-rs> |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/fastrand> |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | <https://github.com/image-rs/fdeflate> |
| fearless_simd | 1.3.0 | Apache-2.0 OR MIT | <https://github.com/linebender/fearless_simd> |
| fearless_simd_macros | 0.1.0 | Apache-2.0 OR MIT | <https://github.com/linebender/fearless_simd> |
| fern | 0.7.1 | MIT | <https://github.com/daboross/fern> |
| field-offset | 0.3.6 | MIT OR Apache-2.0 | <https://github.com/Diggsey/rust-field-offset> |
| filetime | 0.2.30 | MIT/Apache-2.0 | <https://github.com/alexcrichton/filetime> |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | <https://github.com/rust-lang/flate2-rs> |
| flume | 0.11.1 | Apache-2.0/MIT | <https://github.com/zesterer/flume> |
| fnv | 1.0.7 | Apache-2.0 / MIT | <https://github.com/servo/rust-fnv> |
| foldhash | 0.2.0 | Zlib | <https://github.com/orlp/foldhash> |
| font-types | 0.12.7 | MIT OR Apache-2.0 | <https://github.com/googlefonts/fontations> |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | <https://github.com/servo/rust-url> |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-lite | 2.7.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/futures-lite> |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | <https://github.com/rust-lang/futures-rs> |
| gdk | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gdk-pixbuf | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| gdk-pixbuf-sys | 0.22.9 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| gdk-sys | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gdkwayland-sys | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gdkx11 | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gdkx11-sys | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gethostname | 1.1.0 | Apache-2.0 | <https://codeberg.org/swsnr/gethostname.rs.git> |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | <https://github.com/rust-random/getrandom> |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | <https://github.com/rust-random/getrandom> |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | <https://github.com/rust-random/getrandom> |
| gio | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| gio-sys | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| glib | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| glib-macros | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| glib-sys | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| glob | 0.3.4 | MIT OR Apache-2.0 | <https://github.com/rust-lang/glob> |
| global-hotkey | 0.8.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/global-hotkey> |
| glow | 0.17.0 | MIT OR Apache-2.0 OR Zlib | <https://github.com/grovesNL/glow> |
| glutin | 0.32.3 | Apache-2.0 | <https://github.com/rust-windowing/glutin> |
| glutin-winit | 0.5.0 | MIT | <https://github.com/rust-windowing/glutin> |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | <https://github.com/rust-windowing/glutin> |
| glutin_glx_sys | 0.6.1 | Apache-2.0 | <https://github.com/rust-windowing/glutin> |
| glutin_wgl_sys | 0.6.1 | Apache-2.0 | <https://github.com/rust-windowing/glutin> |
| gobject-sys | 0.22.9 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| gtk | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gtk-sys | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| gtk3-macros | 0.19.0 | MIT | <https://github.com/gtk-rs/gtk3-rs> |
| guillotiere | 0.7.0 | MIT/Apache-2.0 | <https://github.com/nical/guillotiere> |
| harfrust | 0.15.0 | MIT | <https://github.com/harfbuzz/harfrust> |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | <https://github.com/rust-lang/hashbrown> |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | <https://github.com/rust-lang/hashbrown> |
| heck | 0.5.0 | MIT OR Apache-2.0 | <https://github.com/withoutboats/heck> |
| hex | 0.4.3 | MIT OR Apache-2.0 | <https://github.com/KokaKiwi/rust-hex> |
| html5ever | 0.40.1 | MIT OR Apache-2.0 | <https://github.com/servo/html5ever> |
| http | 1.6.0 | MIT OR Apache-2.0 | <https://github.com/hyperium/http> |
| http-body | 1.1.0 | MIT | <https://github.com/hyperium/http-body> |
| http-body-util | 0.1.5 | MIT | <https://github.com/hyperium/http-body> |
| httparse | 1.10.1 | MIT OR Apache-2.0 | <https://github.com/seanmonstar/httparse> |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/hybrid-array> |
| hyper | 1.13.0 | MIT | <https://github.com/hyperium/hyper> |
| hyper-rustls | 0.27.10 | Apache-2.0 OR ISC OR MIT | <https://github.com/rustls/hyper-rustls> |
| hyper-util | 0.1.21 | MIT | <https://github.com/hyperium/hyper-util> |
| ico | 0.6.0 | MIT | <https://github.com/mdsteele/rust-ico> |
| icu_collections | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_locale_core | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_normalizer | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_properties | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_properties_data | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| icu_provider | 2.4.0 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| ident_case | 1.0.1 | MIT/Apache-2.0 | <https://github.com/TedDriggs/ident_case> |
| idna | 1.1.0 | MIT OR Apache-2.0 | <https://github.com/servo/rust-url/> |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | <https://github.com/hsivonen/idna_adapter> |
| if-addrs | 0.13.4 | MIT OR BSD-3-Clause | <https://github.com/messense/if-addrs> |
| image | 0.25.10 | MIT OR Apache-2.0 | <https://github.com/image-rs/image> |
| image-webp | 0.2.5 | MIT OR Apache-2.0 | <https://github.com/image-rs/image-webp> |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | <https://github.com/bluss/indexmap> |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | <https://github.com/indexmap-rs/indexmap> |
| infer | 0.22.0 | MIT | <https://github.com/bojand/infer> |
| ipnet | 2.12.3 | MIT OR Apache-2.0 | <https://github.com/krisprice/ipnet> |
| itertools | 0.15.0 | MIT OR Apache-2.0 | <https://github.com/rust-itertools/itertools> |
| itoa | 1.0.19 | MIT OR Apache-2.0 | <https://github.com/dtolnay/itoa> |
| javascriptcore-rs | 2.1.0 | MIT | <https://github.com/tauri-apps/javascriptcore-rs> |
| javascriptcore-rs-sys | 2.1.0 | MIT | <https://github.com/tauri-apps/javascriptcore-rs> |
| json-patch | 5.0.0 | MIT/Apache-2.0 | <https://github.com/idubrov/json-patch> |
| jsonptr | 0.8.2 | MIT OR Apache-2.0 | <https://github.com/chanced/jsonptr> |
| keyboard-types | 0.7.0 | MIT OR Apache-2.0 | <https://github.com/pyfisch/keyboard-types> |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 | <https://github.com/rust-windowing/keyboard-types> |
| keyring | 3.6.3 | MIT OR Apache-2.0 | <https://github.com/hwchen/keyring-rs.git> |
| kurbo | 0.13.1 | Apache-2.0 OR MIT | <https://github.com/linebender/kurbo> |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | <https://github.com/rust-lang-nursery/lazy-static.rs> |
| libappindicator | 0.10.0 | Apache-2.0 OR MIT | <https://crates.io/crates/libappindicator> |
| libappindicator-sys | 0.10.0 | Apache-2.0 OR MIT | <https://crates.io/crates/libappindicator-sys> |
| libc | 0.2.191 | MIT OR Apache-2.0 | <https://github.com/rust-lang/libc> |
| libdbus-sys | 0.2.7 | Apache-2.0/MIT | <https://github.com/diwic/dbus-rs> |
| libloading | 0.8.9 | ISC | <https://github.com/nagisa/rust_libloading/> |
| libloading | 0.9.1 | ISC | <https://github.com/nagisa/rust_libloading/> |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | <https://github.com/linebender/raw_resource_handle> |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | <https://github.com/sunfishcode/linux-raw-sys> |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | <https://github.com/sunfishcode/linux-raw-sys> |
| litemap | 0.8.3 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| litrs | 1.1.0 | MIT OR Apache-2.0 | <https://github.com/LukasKalbertodt/litrs> |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | <https://github.com/Amanieu/parking_lot> |
| log | 0.4.35 | MIT OR Apache-2.0 | <https://github.com/rust-lang/log> |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | <https://github.com/servo/html5ever> |
| mdns-sd | 0.13.11 | Apache-2.0 OR MIT | <https://github.com/keepsimple1/mdns-sd> |
| memchr | 2.8.3 | Unlicense OR MIT | <https://github.com/BurntSushi/memchr> |
| memchr | 2.8.4 | Unlicense OR MIT | <https://github.com/BurntSushi/memchr> |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | <https://github.com/RazrFalcon/memmap2-rs> |
| memoffset | 0.9.1 | MIT | <https://github.com/Gilnaa/memoffset> |
| mime | 0.3.18 | MIT OR Apache-2.0 | <https://github.com/hyperium/mime> |
| minisign-verify | 0.3.0 | MIT | <https://github.com/jedisct1/rust-minisign-verify> |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | <https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide> |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | <https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide> |
| mio | 1.2.5 | MIT | <https://github.com/tokio-rs/mio> |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | <https://github.com/awxkee/moxcms.git> |
| muda | 0.22.2 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/muda> |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT | <https://github.com/hsivonen/multiversion_no_op> |
| new_debug_unreachable | 1.0.6 | MIT | <https://github.com/mbrubeck/rust-debug-unreachable> |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | <https://github.com/paritytech/nohash-hasher> |
| notify-rust | 4.19.0 | MIT OR Apache-2.0 | <https://github.com/hoodie/notify-rust> |
| ntapi | 0.4.3 | Apache-2.0 OR MIT | <https://github.com/MSxDOS/ntapi> |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | <https://github.com/rust-num/num-bigint> |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | <https://github.com/jhpratt/num-conv> |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | <https://github.com/rust-num/num-integer> |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | <https://github.com/rust-num/num-rational> |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | <https://github.com/rust-num/num-traits> |
| num_threads | 0.1.8 | MIT OR Apache-2.0 | <https://github.com/jhpratt/num_threads> |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | <https://github.com/matklad/once_cell> |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | <https://github.com/rustls/openssl-probe> |
| option-ext | 0.2.0 | MPL-2.0 | <https://github.com/soc/option-ext.git> |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | <https://github.com/danieldg/ordered-stream> |
| pango | 0.22.9 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| pango-sys | 0.22.11 | MIT | <https://github.com/gtk-rs/gtk-rs-core> |
| parking | 2.2.1 | Apache-2.0 OR MIT | <https://github.com/smol-rs/parking> |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | <https://github.com/Amanieu/parking_lot> |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | <https://github.com/Amanieu/parking_lot> |
| peniko | 0.6.1 | Apache-2.0 OR MIT | <https://github.com/linebender/peniko> |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | <https://github.com/servo/rust-url/> |
| phf | 0.14.0 | MIT | <https://github.com/rust-phf/rust-phf> |
| phf_generator | 0.14.0 | MIT | <https://github.com/rust-phf/rust-phf> |
| phf_macros | 0.14.0 | MIT | <https://github.com/rust-phf/rust-phf> |
| phf_shared | 0.14.0 | MIT | <https://github.com/rust-phf/rust-phf> |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | <https://github.com/taiki-e/pin-project-lite> |
| piper | 0.2.5 | MIT OR Apache-2.0 | <https://github.com/smol-rs/piper> |
| plist | 1.10.5 | MIT | <https://github.com/ebarnard/rust-plist/> |
| png | 0.18.1 | MIT OR Apache-2.0 | <https://github.com/image-rs/image-png> |
| polling | 3.12.0 | Apache-2.0 OR MIT | <https://github.com/smol-rs/polling> |
| polycool | 0.4.0 | MIT OR Apache-2.0 | <https://github.com/linebender/kurbo> |
| potential_utf | 0.1.6 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | <https://github.com/jhpratt/powerfmt> |
| precomputed-hash | 0.1.1 | MIT | <https://github.com/emilio/precomputed-hash> |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | <https://github.com/bkchr/proc-macro-crate> |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | <https://github.com/dtolnay/proc-macro2> |
| profiling | 1.0.18 | MIT OR Apache-2.0 | <https://github.com/aclysma/profiling> |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | <https://github.com/awxkee/pxfm> |
| quick-error | 2.0.1 | MIT/Apache-2.0 | <http://github.com/tailhook/quick-error> |
| quick-xml | 0.41.0 | MIT | <https://github.com/tafia/quick-xml> |
| quick-xml | 0.42.0 | MIT | <https://github.com/tafia/quick-xml> |
| quote | 1.0.47 | MIT OR Apache-2.0 | <https://github.com/dtolnay/quote> |
| rand | 0.10.4 | MIT OR Apache-2.0 | <https://github.com/rust-random/rand> |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | <https://github.com/rust-random/rand_core> |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | <https://github.com/rust-windowing/raw-window-handle> |
| read-fonts | 0.46.0 | MIT OR Apache-2.0 | <https://github.com/googlefonts/fontations> |
| regex | 1.13.2 | MIT OR Apache-2.0 | <https://github.com/rust-lang/regex> |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | <https://github.com/rust-lang/regex> |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | <https://github.com/rust-lang/regex> |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | <https://github.com/seanmonstar/reqwest> |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | <https://github.com/seanmonstar/reqwest> |
| ring | 0.17.14 | Apache-2.0 AND ISC | <https://github.com/briansmith/ring> |
| rodio | 0.23.0 | MIT OR Apache-2.0 | <https://github.com/RustAudio/rodio> |
| rustc-hash | 2.1.4 | Apache-2.0 OR MIT | <https://github.com/rust-lang/rustc-hash> |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | <https://github.com/bytecodealliance/rustix> |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | <https://github.com/bytecodealliance/rustix> |
| rustls | 0.23.48 | Apache-2.0 OR ISC OR MIT | <https://github.com/rustls/rustls> |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | <https://github.com/rustls/rustls-native-certs> |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | <https://github.com/rustls/pki-types> |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | <https://github.com/rustls/rustls-platform-verifier> |
| rustls-webpki | 0.103.17 | ISC | <https://github.com/rustls/webpki> |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | <https://github.com/dtolnay/ryu> |
| same-file | 1.0.6 | Unlicense/MIT | <https://github.com/BurntSushi/same-file> |
| schannel | 0.1.30 | MIT | <https://github.com/steffengy/schannel-rs> |
| schemars | 0.8.22 | MIT | <https://github.com/GREsau/schemars> |
| schemars_derive | 0.8.22 | MIT | <https://github.com/GREsau/schemars> |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | <https://github.com/alexcrichton/scoped-tls> |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | <https://github.com/bluss/scopeguard> |
| selectors | 0.41.0 | MPL-2.0 | <https://github.com/servo/stylo> |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | <https://github.com/Voultapher/self_cell> |
| semver | 1.0.28 | MIT OR Apache-2.0 | <https://github.com/dtolnay/semver> |
| serde | 1.0.230 | MIT OR Apache-2.0 | <https://github.com/serde-rs/serde> |
| serde-untagged | 0.1.9 | MIT OR Apache-2.0 | <https://github.com/dtolnay/serde-untagged> |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | <https://github.com/serde-rs/serde> |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | <https://github.com/serde-rs/serde> |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 | <https://github.com/serde-rs/serde> |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | <https://github.com/serde-rs/json> |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | <https://github.com/dtolnay/serde-repr> |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | <https://github.com/nox/serde_urlencoded> |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | <https://github.com/jonasbb/serde_with/> |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | <https://github.com/jonasbb/serde_with/> |
| serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 | <https://github.com/chippers/serialize-to-javascript> |
| serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 | <https://github.com/chippers/serialize-to-javascript> |
| servo_arc | 0.5.0 | MIT OR Apache-2.0 | <https://github.com/servo/stylo> |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/hashes> |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | <https://github.com/RustCrypto/hashes> |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | <https://github.com/vorner/signal-hook> |
| simd-adler32 | 0.3.10 | MIT | <https://github.com/mcountryman/simd-adler32> |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | <https://github.com/rusticstuff/simdutf8> |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | <https://github.com/jedisct1/rust-siphash> |
| skrifa | 0.49.0 | MIT OR Apache-2.0 | <https://github.com/googlefonts/fontations> |
| slab | 0.4.12 | MIT | <https://github.com/tokio-rs/slab> |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | <https://github.com/smallvec/smallvec> |
| smithay-client-toolkit | 0.19.2 | MIT | <https://github.com/smithay/client-toolkit> |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | <https://github.com/rust-analyzer/smol_str> |
| socket2 | 0.5.10 | MIT OR Apache-2.0 | <https://github.com/rust-lang/socket2> |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | <https://github.com/rust-lang/socket2> |
| softbuffer | 0.4.8 | MIT OR Apache-2.0 | <https://github.com/rust-windowing/softbuffer> |
| soup3 | 0.9.0 | MIT | <https://gitlab.gnome.org/World/Rust/soup3-rs> |
| soup3-sys | 0.9.0 | MIT | <https://gitlab.gnome.org/World/Rust/soup3-rs> |
| spin | 0.9.9 | MIT | <https://github.com/mvdnes/spin-rs.git> |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | <https://github.com/storyyeller/stable_deref_trait> |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | <https://github.com/nvzqz/static-assertions-rs> |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | <https://github.com/servo/string-cache> |
| strsim | 0.11.1 | MIT | <https://github.com/rapidfuzz/strsim-rs> |
| subtle | 2.6.1 | BSD-3-Clause | <https://github.com/dalek-cryptography/subtle> |
| symphonia | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-bundle-flac | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-bundle-mp3 | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-codec-pcm | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-codec-vorbis | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-core | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-format-ogg | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-format-riff | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-metadata | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| symphonia-utils-xiph | 0.5.5 | MPL-2.0 | <https://github.com/pdeljanov/Symphonia> |
| syn | 2.0.119 | MIT OR Apache-2.0 | <https://github.com/dtolnay/syn> |
| syn | 3.0.10 | MIT OR Apache-2.0 | <https://github.com/dtolnay/syn> |
| sync_wrapper | 1.0.3 | Apache-2.0 | <https://github.com/Actyx/sync_wrapper> |
| synstructure | 0.14.0 | MIT | <https://github.com/mystor/synstructure> |
| sysinfo | 0.40.5 | MIT | <https://github.com/GuillaumeGomez/sysinfo> |
| tao | 0.38.0 | Apache-2.0 | <https://github.com/tauri-apps/tao> |
| tar | 0.4.46 | MIT OR Apache-2.0 | <https://github.com/composefs/tar-rs> |
| tauri | 2.13.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-codegen | 2.8.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-macros | 2.8.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-plugin-autostart | 2.7.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/plugins-workspace> |
| tauri-plugin-global-shortcut | 2.4.1 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/plugins-workspace> |
| tauri-plugin-log | 2.10.2 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/plugins-workspace> |
| tauri-plugin-single-instance | 2.5.5 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/plugins-workspace> |
| tauri-plugin-updater | 2.14.1 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/plugins-workspace> |
| tauri-runtime | 2.13.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-runtime-wry | 2.13.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-utils | 2.11.0 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri> |
| tauri-winrt-notification | 0.8.1 | MIT OR Apache-2.0 | <https://github.com/tauri-apps/winrt-notification> |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | <https://github.com/Stebalien/tempfile> |
| tendril | 0.5.1 | MIT OR Apache-2.0 | <https://github.com/servo/html5ever> |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | <https://github.com/dtolnay/thiserror> |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | <https://github.com/dtolnay/thiserror> |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | <https://github.com/dtolnay/thiserror> |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | <https://github.com/dtolnay/thiserror> |
| time | 0.3.55 | MIT OR Apache-2.0 | <https://github.com/time-rs/time> |
| time-core | 0.1.9 | MIT OR Apache-2.0 | <https://github.com/time-rs/time> |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | <https://github.com/time-rs/time> |
| tinystr | 0.8.5 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| tokio | 1.54.1 | MIT | <https://github.com/tokio-rs/tokio> |
| tokio-macros | 2.7.2 | MIT | <https://github.com/tokio-rs/tokio> |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | <https://github.com/rustls/tokio-rustls> |
| tokio-tungstenite | 0.30.0 | MIT | <https://github.com/snapview/tokio-tungstenite> |
| tokio-util | 0.7.20 | MIT | <https://github.com/tokio-rs/tokio> |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| toml_edit | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | <https://github.com/toml-rs/toml> |
| tower | 0.5.3 | MIT | <https://github.com/tower-rs/tower> |
| tower-http | 0.6.11 | MIT | <https://github.com/tower-rs/tower-http> |
| tower-layer | 0.3.3 | MIT | <https://github.com/tower-rs/tower> |
| tower-service | 0.3.3 | MIT | <https://github.com/tower-rs/tower> |
| tracing | 0.1.44 | MIT | <https://github.com/tokio-rs/tracing> |
| tracing-attributes | 0.1.31 | MIT | <https://github.com/tokio-rs/tracing> |
| tracing-core | 0.1.36 | MIT | <https://github.com/tokio-rs/tracing> |
| tray-icon | 0.27.0 | MIT OR Apache-2.0 | <https://github.com/tauri-apps/tray-icon> |
| try-lock | 0.2.5 | MIT | <https://github.com/seanmonstar/try-lock> |
| tungstenite | 0.30.0 | MIT OR Apache-2.0 | <https://github.com/snapview/tungstenite-rs> |
| typed-path | 0.13.0 | MIT OR Apache-2.0 | <https://github.com/chipsenkbeil/typed-path> |
| typeid | 1.0.3 | MIT OR Apache-2.0 | <https://github.com/dtolnay/typeid> |
| typenum | 1.20.1 | MIT OR Apache-2.0 | <https://github.com/paholg/typenum> |
| unicode-general-category | 1.1.0 | Apache-2.0 | <https://github.com/yeslogic/unicode-general-category> |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | <https://github.com/dtolnay/unicode-ident> |
| unicode-properties | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | <https://github.com/unicode-rs/unicode-properties> |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | <https://github.com/unicode-rs/unicode-segmentation> |
| untrusted | 0.9.0 | ISC | <https://github.com/briansmith/untrusted> |
| url | 2.5.9 | MIT OR Apache-2.0 | <https://github.com/servo/rust-url> |
| urlpattern | 0.6.0 | MIT | <https://github.com/denoland/rust-urlpattern> |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | <https://github.com/hsivonen/utf8_iter> |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | <https://github.com/hsivonen/utf_types> |
| uuid | 1.29.3 | Apache-2.0 OR MIT | <https://github.com/uuid-rs/uuid> |
| vello_common | 0.4.0 | Apache-2.0 OR MIT | <https://github.com/linebender/vello> |
| vello_cpu | 0.4.0 | Apache-2.0 OR MIT | <https://github.com/linebender/vello> |
| walkdir | 2.5.1 | Unlicense/MIT | <https://github.com/BurntSushi/walkdir> |
| want | 0.3.2 | MIT | <https://github.com/seanmonstar/want> |
| wayland-backend | 0.3.17 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-client | 0.31.15 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-csd-frame | 0.3.0 | MIT | <https://github.com/rust-windowing/wayland-csd-frame> |
| wayland-cursor | 0.31.14 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-protocols | 0.32.13 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-protocols-plasma | 0.3.12 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-protocols-wlr | 0.3.12 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-scanner | 0.31.11 | MIT | <https://github.com/smithay/wayland-rs> |
| wayland-sys | 0.31.11 | MIT | <https://github.com/smithay/wayland-rs> |
| web-time | 1.1.0 | MIT OR Apache-2.0 | <https://github.com/daxpedda/web-time> |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | <https://github.com/servo/html5ever> |
| webkit2gtk | 3.1.0 | MIT | <https://github.com/tauri-apps/webkit2gtk-rs> |
| webkit2gtk-sys | 3.1.0 | MIT | <https://github.com/tauri-apps/webkit2gtk-rs> |
| webview2-com | 0.39.1 | MIT | <https://github.com/wravery/webview2-rs> |
| webview2-com-macros | 0.8.1 | MIT | <https://github.com/wravery/webview2-rs> |
| webview2-com-sys | 0.39.1 | MIT | <https://github.com/wravery/webview2-rs> |
| winapi | 0.3.9 | MIT/Apache-2.0 | <https://github.com/retep998/winapi-rs> |
| winapi-util | 0.1.11 | Unlicense OR MIT | <https://github.com/BurntSushi/winapi-util> |
| window-vibrancy | 0.8.1 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/tauri-plugin-vibrancy> |
| windows | 0.62.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-registry | 0.6.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-sys | 0.60.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-targets | 0.53.5 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows-version | 0.1.7 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| windows_x86_64_msvc | 0.53.1 | MIT OR Apache-2.0 | <https://github.com/microsoft/windows-rs> |
| winit | 0.30.13 | Apache-2.0 | <https://github.com/rust-windowing/winit> |
| winnow | 1.0.5 | MIT | <https://github.com/winnow-rs/winnow> |
| winreg | 0.56.0 | MIT | <https://github.com/gentoo90/winreg-rs> |
| writeable | 0.6.4 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| wry | 0.58.2 | Apache-2.0 OR MIT | <https://github.com/tauri-apps/wry> |
| x11 | 2.21.0 | MIT | <https://github.com/AltF02/x11-rs.git> |
| x11-dl | 2.21.0 | MIT | <https://github.com/AltF02/x11-rs.git> |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | <https://github.com/psychon/x11rb> |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | <https://github.com/psychon/x11rb> |
| xattr | 1.7.0 | MIT OR Apache-2.0 | <https://github.com/Stebalien/xattr> |
| xcursor | 0.3.12 | MIT | <https://github.com/esposm03/xcursor-rs> |
| xkbcommon-dl | 0.4.2 | MIT | <https://github.com/rust-windowing/xkbcommon-dl> |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | <https://github.com/notgull/xkeysym> |
| yoke | 0.8.4 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| yoke-derive | 0.8.4 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zbus | 5.19.0 | MIT | <https://github.com/z-galaxy/zbus/> |
| zbus_macros | 5.19.0 | MIT | <https://github.com/z-galaxy/zbus/> |
| zbus_names | 4.3.5 | MIT | <https://github.com/z-galaxy/zbus/> |
| zcheapstr | 1.4.0 | MIT | <https://github.com/z-galaxy/zcheapstr/> |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | <https://github.com/google/zerocopy> |
| zerofrom | 0.1.8 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | <https://github.com/RustCrypto/utils> |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | <https://github.com/RustCrypto/utils> |
| zerotrie | 0.2.5 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zerovec | 0.11.9 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zerovec-derive | 0.11.7 | Unicode-3.0 | <https://github.com/unicode-org/icu4x> |
| zip | 9.9.0 | MIT | <https://github.com/zip-rs/zip2> |
| zmij | 1.0.23 | MIT | <https://github.com/dtolnay/zmij> |
| zune-core | 0.5.4 | MIT OR Apache-2.0 OR Zlib | <https://github.com/etemesi254/zune-image> |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | <https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg> |
| zvariant | 5.15.1 | MIT | <https://github.com/z-galaxy/zbus/> |
| zvariant_derive | 5.15.1 | MIT | <https://github.com/z-galaxy/zbus/> |
| zvariant_utils | 4.2.0 | MIT | <https://github.com/z-galaxy/zbus/> |

## Licenses that need a note

- **MPL-2.0** components (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`, `symphonia*`) are used unmodified; their source is available at the repositories above.
- **Apache-2.0** components: the license text is at <https://www.apache.org/licenses/LICENSE-2.0>.
- **Unicode-3.0** (`icu_*` crates): <https://www.unicode.org/license.txt>.
- **Fonts** in the light quick panel, unmodified from the crate `epaint_default_fonts`: Ubuntu Light (Ubuntu Font Licence 1.0), Noto Emoji (SIL Open Font License 1.1), Hack (MIT and Bitstream Vera License, Copyright 2018 Source Foundry Authors, Copyright 2003 Bitstream Inc.) and a part of emoji-icon-font (MIT, Copyright 2014 John Slegers). The license texts are in the crate's `fonts` folder: <https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts/fonts>.
