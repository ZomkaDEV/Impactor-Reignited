# Impactor-Reignited

This is an unofficial fork of Impactor by claration, [following her decision to archive the project](https://claration.dev/posts/2026-12-4-leaving-an-impact/).

This fork currently exists for me personally, as I rely on Impactor's features like auto-refresh that don't sideloaders don't provide. This fork already includes some changes (eg. my Apple TV support PR), and like the upstream project, this project will not allow AI slop to be contributed.

The original README can be found [here](https://github.com/ZomkaDEV/Impactor-Reignited/blob/main/.github/README.original.md).

Features that this fork adds:
* Wireless Apple TV support
* Merge PRs [#313](https://github.com/claration/impactor/pull/313), [#320](https://github.com/claration/impactor/pull/320), and [#322](https://github.com/claration/impactor/pull/322)
* Fix auto-refresh not working for Mac targets
* The ability to choose an Anisette server
* Fixes for -20970 and -29004

## FAQ
- Q: I'm getting 503 when trying to log into my account!
  - A: Try a different Anisette server. You can set one in settings, a list of public Anisette servers can be found here: https://servers.sidestore.io/servers.json

## Acknowledgements

- [CLARATION](https://github.com/claration) – The original maker of Impactor.
- [Paige](https://github.com/ssalggnikool) – Icon & flatpak distribution.
- [SideStore](https://github.com/SideStore/apple-private-apis) – Grandslam auth & Omnisette.
- [gms.py](https://gist.github.com/JJTech0130/049716196f5f1751b8944d93e73d3452) – Grandslam auth API references.
- [isideload](https://github.com/nab138/isideload) - Code for properly grabbing Xcode token, fixes for -20970 and -29004.
- [Sideloader](https://github.com/Dadoum/Sideloader) – Apple Developer API references.
- [PyDunk](https://github.com/nythepegasus/PyDunk) – `v1` Apple Developer API references.
- [idevice](https://github.com/jkcoxson/idevice) – Used for communication with `installd`, specifically for sideloading the apps to your devices.
- [apple-codesign-rs](https://github.com/indygreg/apple-platform-rs) – Codesign alternative, modified and extended upon to work for Impactor.

<a href="https://github.com/iced-rs/iced">
  <img src="https://gist.githubusercontent.com/hecrj/ad7ecd38f6e47ff3688a38c79fd108f0/raw/74384875ecbad02ae2a926425e9bcafd0695bade/color.svg" width="130px">
</a>

## License

Project is licensed under the MIT license. You can see the full details of the license [here](https://github.com/ZomkaDEV/Impactor-Reignited/blob/main/LICENSE). Some components may be licensed under different licenses, see their respective directories for details.