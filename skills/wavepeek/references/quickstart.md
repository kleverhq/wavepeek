# Quickstart

This page takes you from installation to your first `wavepeek` query.

## Install

Install a prebuilt binary for VCD, FST, or [GHW](waveforms.md#ghw) input.

To install a specific version, see the instructions for the required release on [Releases](https://github.com/kleverhq/wavepeek/releases).

Otherwise, follow the instructions below to install the latest version.

macOS and Linux:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://kleverhq.github.io/wavepeek/install.sh | sh
```

Windows PowerShell:

```bash
powershell -ExecutionPolicy Bypass -c "irm https://kleverhq.github.io/wavepeek/install.ps1 | iex"
```

Cargo is also available as a fallback:

```bash
cargo install wavepeek
```

Or install from source (clone the repository first):

```bash
cargo install --path .
```

## Install with FSDB

FSDB support is source-only and requires Linux x86_64 and the Synopsys Verdi FSDB Reader SDK. Before running the command below, set `VERDI_HOME` to a valid Verdi installation.

```bash
cargo install wavepeek --features fsdb
```

To check whether FSDB is enabled in the current binary, use `--help`:

```text
$ wavepeek --help | grep FSDB
- FSDB - enabled
```

## Install with SHM

SHM support requires Linux x86_64 GNU and a compatible Xcelium reader (2021 or later).
Set `XCELIUM_HOME` to that installation before building:

```bash
cargo install wavepeek --features shm
```

Keep the selected installation available at runtime. If its `libsst2.so` has an ELF SONAME, configure the loader before the first run. See [Runtime setup for SHM and WDB](#runtime-setup-for-shm-and-wdb).

```bash
wavepeek info --waves recording.shm
```

Use the complete SHM directory containing its `.dsn` and `.trn` files.

## Install with WLF

WLF requires Linux x86_64 GNU, a compatible Questa installation, a C11 compiler, and binutils. Set `QUESTA_HOME` to the installation before building. The SDK must provide `include/wlf_api.h` and `linux_x86_64/libwlf.so`. Ondas requires the library without an ELF SONAME.

```bash
cargo install wavepeek --features wlf
wavepeek info --waves recording.wlf
```

The binary links the absolute library path. Keep the installation available at that path when running the binary. Rebuild if the SDK path changes.

`wavepeek --help` reports the enabled features. See [Waveform formats](waveforms.md) for format limits.

## Install with VWDB

VWDB support requires Linux x86_64 GNU, a C++17 compiler, zlib development files, and a compatible Xcelium reader. Set `XCELIUM_HOME` to that installation when building. Keep the selected installation available at runtime.

```bash
cargo install wavepeek --features vwdb
wavepeek info --waves ida.db/ida.vwdb
```

Pass the directory that contains `vwdb_info.json` and the design components. See [Waveform formats](waveforms.md#vwdb) for recording selection. Combine features with a comma-separated list such as `--features shm,vwdb`. `wavepeek --help` reports the enabled features.

## Install with WDB

WDB support requires Linux x86_64 GNU, a C++17 compiler, binutils, and a compatible Vivado reader. Set `XILINX_VIVADO` to the Vivado installation before building.

```bash
cargo install wavepeek --features wdb
```

Configure the same installation before the first run. See [Runtime setup for SHM and WDB](#runtime-setup-for-shm-and-wdb).

```bash
wavepeek info --waves recording.wdb
```

## Runtime setup for SHM and WDB

Export the variables for your reader once per shell session. Subsequent `wavepeek` commands in that shell inherit them.

### SHM

If the selected `libsst2.so` has an ELF SONAME, set `XCELIUM_HOME` to the installation used for the build and create the symlink once. This exposes the reader without also exposing Xcelium's bundled C++ runtime.

```bash
mkdir -p "$HOME/.local/lib/wavepeek-shm"
ln -sfn "$XCELIUM_HOME/tools/lib/64bit/libsst2.so" "$HOME/.local/lib/wavepeek-shm/libsst2.so"
```

Add the symlink directory to the loader search path in each shell:

```bash
export LD_LIBRARY_PATH="$HOME/.local/lib/wavepeek-shm${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

### WDB

Set `XILINX_VIVADO` to the installation used for the build before running these commands in a new shell. Set `RDI_DATADIR` to its data directory. Add its library directory if the loader does not already find the required libraries there.

```bash
export RDI_DATADIR="$XILINX_VIVADO/data"
export LD_LIBRARY_PATH="$XILINX_VIVADO/lib/lnx64.o${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

## Setup skill

The `wavepeek` skill is bundled into the binary. Besides `SKILL.md`, it includes reference documentation, examples and helper scripts.
To extract the skill bundle, use:

```bash
wavepeek skill <OUTPUT-DIRECTORY>
```

Alternatively, copy and paste this into your agent:

```text
Check whether `wavepeek` is installed:

wavepeek --version

If that succeeds, run:

wavepeek skill ./wavepeek-skill

`wavepeek skill <DIRECTORY>` extracts the complete, version-matched skill package into a new or empty directory. Install the entire extracted package according to your agent harness's skill rules. Replace the older skill entirely if the extracted version is newer.
```

## First run

Run `wavepeek -V` for the version number or `wavepeek --version` for the full name and version. Git builds without a matching local release tag append `-dev+` and the first eight characters of the WavePeek commit ID.

Start with a waveform dump. Example dumps are available from [Ondas fixtures](https://github.com/kleverhq/ondas-fixtures#installation). Follow its installation instructions to download and verify selected waveforms.

Check the dump bounds and time unit:

```bash
wavepeek info --waves your_waves.fst
```

Discover the hierarchy:

```bash
wavepeek scope --waves your_waves.fst --tree
```

## Next steps

Learn concepts:

- [Commands](commands.md) - command model and common conventions.
- [Waveform formats](waveforms.md) - formats, performance, and optional native readers.
- [Paths, signals and scopes](paths.md) - canonical paths, relative paths, and bit projections.
- [Time units and windows](timeunits.md) - time tokens and query boundaries.
- [Clocks and sampling](sampling.md) - event times, sample times, and pre-edge sampling.
- [Boolean conditions](predicates.md) - Boolean expressions over waveform values.

Get practical usage examples:

- [Explore dump](explore-dump.md) - get dump bounds, navigate the hierarchy, and search signals.
- [Inspect values](inspect-values.md) - sample values at explicit points and get a table of changes.
- [Evaluate properties](evaluate-properties.md) - evaluate Boolean expressions and check whether a property holds.
- [Extract transfers](extract-transfers.md) - find transfers and get payload data under handshakes and valid/ready strobes.
- [Extract AMBA AXI](extract-axi.md) - map signals, get a table of transfers, and use AXI profiles.
- [Extract AMBA AXI-Stream](extract-axis.md) - map signals, get a table of transfers, and use AXI-Stream profiles.
- [Extract AMBA AHB](extract-ahb.md) - map signals, get a table of phase events, and use AHB profiles.
- [Extract AMBA APB](extract-apb.md) - map signals, get a table of phase events, and use APB profiles.
- [Extract AMBA ATB](extract-atb.md) - map signals, get a table of events, and use ATB profiles.
