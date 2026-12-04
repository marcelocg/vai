pub struct Playlist {
    title: String,
    songs: Vec<String>,
}

impl Playlist {
    pub fn add(&mut self, song: String) {
        self.songs.push(song);
        self.announce();
    }

    pub fn announce(&self) {
        println!("{}: {} songs", self.title, self.songs.len());
    }

    pub fn title_mut<'a>(&'a mut self) -> &'a mut String {
        &mut self.title
    }
}
