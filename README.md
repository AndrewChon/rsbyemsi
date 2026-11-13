# rsbyemsi

Provides a mechanism to uninstall packages via upgrade code.

## Impetus

Every new version of a product must have its own unique [product code](https://learn.microsoft.com/en-us/windows/win32/msi/productcode). That is to say, a product code refers to **one specific version** of a product, not the product as a whole.

Therefore, uninstalling across versions is often accomplished by searching for the [product name](https://learn.microsoft.com/en-us/windows/win32/msi/productname) (and maybe the [manufacturer](https://learn.microsoft.com/en-us/windows/win32/msi/manufacturer)). However, this approach is imperfect for a variety of reasons, primarily because of its broad scope and the fragility of a fixed product name query.

On the other hand, [upgrade codes](https://learn.microsoft.com/en-us/windows/win32/msi/upgradecode) identify a product across versions, but, unlike product codes, they cannot be used directly with `msiexec.exe`. This utility solves that problem.

## Usage

```powershell
.\rsbyemsi.exe -x "some-upgrade-code" -v "SOMEPROP=1" -v "/someswitch"
```

The `/quiet` and `/norestart` switches are already passed to `msiexec.exe` by this utility.

This utility generally returns the same exit codes as `msiexec.exe`, with the exception of command-line validation errors, which yield a 2.

## Finding upgrade codes

You can use [Orca](https://learn.microsoft.com/en-us/windows/win32/msi/orca-exe) to open a package's database or, if a version of the product is installed on your machine, query WMI:

```powershell
$ProductCode = '{xxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}'
$params = @{
    ClassName = 'Win32_Property'
    Filter    = "ProductCode='$ProductCode' AND Property='UpgradeCode'"
    Property  = 'Value'
}
$UpgradeCode = (Get-CimInstance @params).Value
```

## FAQ

### Why am I getting "product not found?"

Some MSI packages are actually bundles of individual packages, each with its own upgrade code. Use _those_ upgrade codes instead.

## Building from source

### Requirements

- Rust 1.99.0
- PowerShell 5.1+
- Visual Studio Build Tools 2026
    - Desktop development with C++
    - MSVC Build Tools for x64/x86
    - Windows 11 SDK

Run `.\build.ps1`.