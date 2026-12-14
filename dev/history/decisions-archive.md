# Replaced decisions

`D-NNN | date | step | decision | reason`

| D-046 | 2026-12-11 | phase-3/05 | Yocto layer meta-glidepane: source recipe (cargo class) only for releases with Rust >= 1.85 (whinlatter+), prebuilt glibc 2.31 binary recipe for kirkstone..walnascar; Inter 4.1 from the upstream release; CI parses + fetches, no image build | Yocto Rust is 1.59-1.84 before whinlatter; a full build does not fit a hosted runner | → replaced by D-053
