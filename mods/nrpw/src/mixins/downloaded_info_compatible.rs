fn force_compatible(value: PackInfo) -> PackInfo {
    PackInfo {
        compat: Compat::Compatible,
        ..value
    }
}
