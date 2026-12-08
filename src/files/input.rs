use std::io::Result;

pub fn read_audio_file(filepath: &str) -> Result<()> {
    let mut ictx = ffmpeg_next::format::input(filepath)?;
    let stream = ictx
        .streams()
        .best(ffmpeg_next::media::Type::Audio)
        .ok_or(ffmpeg_next::Error::StreamNotFound)?;
    let decoder = ffmpeg_next::codec::context::Context::from_parameters(stream.parameters())?
        .decoder()
        .audio()?;
    for (stream, packet) in ictx.packets() {
        if stream.index() == audio_index {
            decoder.send_packet(&packet)?;
            // drain: receive_frame(&mut frame) in a loop,
            // stop when it returns EAGAIN-style error
        }
    }
    Ok(())
}
