mod files;

fn main() {
    println!("Hello, world!");
    let audio_path = "assets/Return To Me.mp3";
    files::input::read_audio_file(audio_path);
}
