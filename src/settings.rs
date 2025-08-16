pub mod settings {

    pub struct Settings {
        pub nightscout_url: String,
        db: sled::Db,
    }

    pub fn load_db() {
        todo!();
    }
}