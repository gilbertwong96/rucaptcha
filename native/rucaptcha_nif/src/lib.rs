use rustler::{Binary, Env, OwnedBinary};

mod captcha;

// Every option crosses the NIF boundary as its own argument; packing them into a
// tuple would only add decoding work on each call.
#[allow(clippy::too_many_arguments)]
#[rustler::nif(schedule = "DirtyCpu")]
fn create<'a>(
    env: Env<'a>,
    length: usize,
    difficulty: usize,
    line: bool,
    noise: bool,
    circle: bool,
    format: String,
    width: u32,
    height: u32,
) -> (String, Binary<'a>) {
    let captcha = captcha::CaptchaBuilder::new()
        .length(length)
        .difficulty(difficulty)
        .line(line)
        .noise(noise)
        .circle(circle)
        .format(captcha::Format::parse(&format))
        .width(width)
        .height(height)
        .build();

    (captcha.text, into_binary(env, captcha.image))
}

fn into_binary<'a>(env: Env<'a>, bytes: Vec<u8>) -> Binary<'a> {
    OwnedBinary::from_slice(&bytes).release(env)
}

rustler::init!("Elixir.Rucaptcha.Native");
