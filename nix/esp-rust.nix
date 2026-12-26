# Rust toolchain fork with Xtensa support
{
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
  libxml2_13,
}:
let
  version = "1.98.1.0";
  clangVersion = "esp-21.1.3_20260408";
  rustBuild = "https://github.com/esp-rs/rust-build/releases/download/v${version}";
in
stdenv.mkDerivation {
  pname = "esp-rust";
  inherit version;

  srcs = [
    (fetchurl {
      url = "${rustBuild}/rust-${version}-x86_64-unknown-linux-gnu.tar.xz";
      hash = "sha256-u38+zDa3QdyfVlVGKST+k6hiDXw0nFn5moZIkoztmpo=";
    })
    (fetchurl {
      url = "${rustBuild}/rust-src-${version}.tar.xz";
      hash = "sha256-wZ5aQKYl32SEVKlyovsvMDFE1CcEraeHzco6D1nKDMw=";
    })
    (fetchurl {
      url = "https://github.com/espressif/llvm-project/releases/download/${clangVersion}/libs-clang-${clangVersion}-x86_64-linux-gnu.tar.xz";
      hash = "sha256-x1QG9fCh/paSzfbmYoy73z8l5XIbtY1eVUDqdW0Rl/M=";
    })
  ];
  sourceRoot = ".";

  nativeBuildInputs = [ autoPatchelfHook ];
  buildInputs = [
    zlib
    libxml2_13
    stdenv.cc.cc.lib
  ];

  installPhase = ''
    runHook preInstall
    bash rust-nightly-x86_64-unknown-linux-gnu/install.sh --prefix=$out --disable-ldconfig \
      --without=rust-docs,rust-docs-json-preview
    bash rust-src-nightly/install.sh --prefix=$out --disable-ldconfig
    cp -r esp-clang $out/esp-clang
    runHook postInstall
  '';
}
