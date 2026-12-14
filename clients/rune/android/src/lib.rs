pub fn start() {
    rune::App::new(siyuan_shell::spec()).run();
}

rune::android_main!(start);

#[cfg(test)]
mod tests {
    #[test]
    fn manifest_points_at_this_cdylib() {
        let manifest = include_str!("../AndroidManifest.xml");
        assert!(manifest.contains(r#"android:value="siyuan_rune_android""#));
        assert!(
            manifest.contains(r#"android:theme="@android:style/Theme.DeviceDefault.NoActionBar""#)
        );
        assert!(manifest.contains(r#"android:windowSoftInputMode="adjustNothing""#));
    }
}
