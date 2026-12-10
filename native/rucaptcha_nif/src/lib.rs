use rustler::{Binary, Env, OwnedBinary};

mod captcha;

#[rustler::nif(schedule = "DirtyCpu")]
fn create<'a>(
    env: Env<'a>,
    length: usize,
    difficulty: usize,
    line: bool,
    noise: bool,
    circle: bool,
    format: String,
) -> (String, Binary<'a>) {
    let captcha = captcha::CaptchaBuilder::new()
        .length(length)
        .difficulty(difficulty)
        .line(line)
        .noise(noise)
        .circle(circle)
        .format(captcha::Format::parse(&format))
        .build();

    (captcha.text, into_binary(env, captcha.image))
}

fn into_binary<'a>(env: Env<'a>, bytes: Vec<u8>) -> Binary<'a> {
    OwnedBinary::from_slice(&bytes).release(env)
}

rustler::init!("Elixir.Rucaptcha.Native");
