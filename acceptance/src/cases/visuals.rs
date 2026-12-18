use super::*;

fn light(b: &mut Browser, s: &Site) {
    b.visit(&s.url("/light"), "Light surfaces");
    assert!(until(2500, || {
        b.js("!!document.querySelector('#insert') && document.images[0].naturalWidth===80 && document.querySelector('iframe').contentDocument.readyState==='complete'")==true
    }));
    assert!(
        until(4000, || {
            let sample = b.pixels(0, 20, 170, 1);
            sample.iter().any(|p| *p != sample[0])
        }),
        "text never painted"
    );
    pause(100);
}

fn luminance(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = rgb.map(|channel| {
        let v = f64::from(channel) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn dark(pixel: [u8; 3]) -> Check {
    require!(luminance(pixel) < 0.18, "light surface {pixel:?}");
    Ok(())
}

pub fn dark_background(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    dark(b.pixel(320, 420))
}

pub fn readable_ink(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    let bg = luminance(b.pixel(425, 30));
    let fg = b
        .pixels(0, 4, 220, 54)
        .into_iter()
        .map(luminance)
        .fold(0., f64::max);
    let ratio = (fg + 0.05) / (bg + 0.05);
    require!(
        ratio >= 4.5,
        "light-on-dark contrast {ratio:.2}, expected at least 4.5"
    );
    Ok(())
}

pub fn late_surface(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    dark(b.pixel(80, 98))
}
pub fn embedded_frame(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    dark(b.pixel(125, 195))
}
pub fn preserve_dark_panel(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    dark(b.pixel(170, 356))
}

pub fn no_white_flash(b: &mut Browser, s: &Site) -> Check {
    b.open(&s.url("/light"));
    let start = Instant::now();
    let mut peak = 0.;
    let mut samples = 0;
    while start.elapsed().as_millis() < 900 {
        let pixel = b.pixel(320, 420);
        peak = f64::max(peak, luminance(pixel));
        samples += 1;
        pause(8);
    }
    assert!(samples >= 10 && b.wait_title("Light surfaces", 4000));
    require!(
        peak < 0.85,
        "bright frame sampled during navigation, peak luminance {peak:.2}"
    );
    Ok(())
}

pub fn preserve_media(b: &mut Browser, s: &Site) -> Check {
    light(b, s);
    for x in [40, 120] {
        let pixel = b.pixel(x, 270);
        require!(
            pixel
                .into_iter()
                .zip([237, 72, 55])
                .all(|(a, b)| a.abs_diff(b) < 12),
            "media sample at {x} rendered {pixel:?}"
        );
    }
    Ok(())
}

fn inventory(b: &mut Browser, s: &Site) {
    b.visit(&s.url("/ads"), "Ad inventory");
    assert!(until(3000, || b.js("window.attempts===2") == true));
    pause(130);
}

pub fn block_network_ad(b: &mut Browser, s: &Site) -> Check {
    inventory(b, s);
    require!(
        s.hits("/ads/banner.js") == 0 && b.js("window.adRan!==true") == true,
        "banner script requested or executed"
    );
    Ok(())
}

pub fn collapse_ad_space(b: &mut Browser, s: &Site) -> Check {
    inventory(b, s);
    let gap=b.js("document.querySelector('#after').getBoundingClientRect().top-document.querySelector('#before').getBoundingClientRect().bottom");
    require!(gap == 0, "reserved ad gap {gap}px");
    Ok(())
}

pub fn remove_reinserted_ad(b: &mut Browser, s: &Site) -> Check {
    inventory(b, s);
    require!(
        b.js("!document.querySelector('#late')?.getClientRects().length") == true,
        "reinserted advertisement retained layout"
    );
    Ok(())
}

pub fn preserve_editorial_content(b: &mut Browser, s: &Site) -> Check {
    inventory(b, s);
    require!(s.hits("/editorial.js")==1 && b.js("window.articleRan===true && document.querySelector('#editorial')?.offsetHeight===61")==true,"legitimate script or article removed");
    Ok(())
}

#[test]
fn contrast_endpoints_are_calibrated() {
    assert_eq!(luminance([0; 3]), 0.);
    assert!((luminance([255; 3]) - 1.).abs() < 0.001);
}
