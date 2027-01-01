fn force_compatible(mut value: Vec<PackInfo>) -> Vec<PackInfo> {
    for info in &mut value {
        info.compat = Compat::Compatible;
    }
    value
}
