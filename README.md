# rsbyemsi

Provides a mechanism to uninstall packages via upgrade code.

## Impetus

Every new version of a product must have its own unique [product code](https://learn.microsoft.com/en-us/windows/win32/msi/productcode). That is to say, a product code refers to **one specific version** of a product, not the product as a whole.

Therefore, uninstalling across versions is often accomplished by searching for the [product name](https://learn.microsoft.com/en-us/windows/win32/msi/productname) (and maybe the [manufacturer](https://learn.microsoft.com/en-us/windows/win32/msi/manufacturer)). However, this approach is imperfect for a variety of reasons, primarily because of its broad scope and the fragility of a fixed product name query.

On the other hand, [upgrade codes](https://learn.microsoft.com/en-us/windows/win32/msi/upgradecode) identify a product across versions, but, unlike product codes, they cannot be used directly with `msiexec.exe`. This utility solves that problem.

## Usage

Use the `--help` switch to learn more about the subcommands and their parameters.

### Reading a package's upgrade code

```powershell
rsbyemsi inspect '.\some-pkg.msi'
```

### Uninstalling a package

```powershell
rsbyemsi uninstall '{SOME-UPGRADE-CODE}'
```

When uninstalling a product, this utility generally returns the same exit codes as `msiexec.exe`, with the exception of command-line validation errors, which yield a 2.

## FAQ

### Why am I getting "product not found?"

Some MSI packages are actually bundles of individual packages, each with its own upgrade code. Use _those_ upgrade codes instead. You can use [Orca](https://learn.microsoft.com/en-us/windows/win32/msi/orca-exe) to manually inspect an MSI package.

## Building from source

### Requirements

- Rust 1.99
- PowerShell v7.4+
- Visual Studio Build Tools 2026
    - Desktop development with C++
    - MSVC Build Tools for x64/x86
    - Windows 11 SDK

Run `.\build.ps1`.
