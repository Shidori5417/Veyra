use crate::{App, Status, ui::Canvas};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Power,
    Auto,
    Settings,
    Theme,
    Motion,
    Language,
    Profile,
    Min,
    Max,
    Exit,
    Drag,
    None,
}
use Action::*;
pub fn hit(x: f32, y: f32, panel: bool) -> Action {
    if !(0. ..1432.).contains(&x) || !(0. ..944.).contains(&y) {
        return None;
    }
    if y < 80. {
        return match x as i32 {
            1350.. => Exit,
            1276.. => Max,
            1200.. => Min,
            _ => Drag,
        };
    }
    if y > 856. {
        return if x > 1210. {
            Settings
        } else if x < 360. {
            Auto
        } else {
            None
        };
    }
    if panel {
        return if !(350. ..1082.).contains(&x) {
            Settings
        } else {
            match y as i32 {
                320..=425 => Theme,
                426..=525 => Motion,
                526..=625 => Language,
                626..=740 => Settings,
                _ => None,
            }
        };
    }
    if (x - 716.).hypot(y - 299.) < 171.
        || ((574. ..858.).contains(&x) && (620. ..694.).contains(&y))
    {
        Power
    } else if x > 952. && (720. ..850.).contains(&y) {
        Profile
    } else {
        None
    }
}
pub fn paint(c: &mut Canvas, app: &App) {
    let en = app.settings.en;
    let tr = |a: &'static str, b: &'static str| if en { b } else { a };
    let (fg, sub, card, btn, line) = if app.settings.dark {
        (0xf7f7ff, 0xc3c4d9, 0x25263b, 0x343753, 0x51536b)
    } else {
        (0x10111a, 0x535569, 0xe7e8f8, 0xfafaff, 0xc9cbe2)
    };
    c.image.fill(tiny_skia::Color::TRANSPARENT);
    c.path(
        &[(35., 24.), (52., 24.), (70., 60.), (53., 60.)],
        0.,
        0x3894ff,
    );
    c.path(
        &[(53., 60.), (71., 24.), (87., 24.), (69., 60.)],
        0.,
        0x5042ff,
    );
    c.path(
        &[(44., 42.), (61., 42.), (69., 60.), (53., 60.)],
        0.,
        0x4024ed,
    );
    c.text("Veyra", 148, 55, 36, true, fg);
    c.path(&[(1228., 38.), (1246., 38.)], 2., fg);
    c.rect([1303., 28., 20., 20.], 4., fg);
    c.rect([1305., 30., 16., 16.], 2., btn);
    for sign in [-1., 1.] {
        c.path(
            &[(1377., 38. + sign * 9.), (1395., 38. - sign * 9.)],
            2.,
            fg,
        )
    }
    let (title, desc, label, dot) = match app.status {
        Status::Connected => (
            tr("Bağlandı", "Connected"),
            tr("Discord erişimi etkin", "Discord access enabled"),
            tr("Bağlantıyı kes", "Disconnect"),
            0x15ca69,
        ),
        Status::Checking => (
            tr("Kontrol ediliyor", "Checking"),
            tr("Discord bağlantısı sınanıyor", "Testing Discord access"),
            tr("İptal", "Cancel"),
            0x367aff,
        ),
        Status::Failed => (
            tr("Bağlantı kurulamadı", "Connection failed"),
            tr(
                "Ağını ve Discord kurulumunu kontrol et",
                "Check network and Discord installation",
            ),
            tr("Tekrar dene", "Retry"),
            0xf15c57,
        ),
        Status::Off => (
            tr("Bağlı değil", "Disconnected"),
            tr("Discord için hazır", "Ready for Discord"),
            tr("Bağlan", "Connect"),
            0x9699aa,
        ),
    };
    c.text(title, 738, 548, 53, true, fg);
    c.circle(712. - title.chars().count() as f32 * 13.8, 529., 12., dot);
    c.text(desc, 716, 596, 30, false, sub);
    c.rect([580., 625., 272., 62.], 31., line);
    c.rect(
        [582., 627., 268., 58.],
        29.,
        if app.hover == Power { 0xc2d4ff } else { btn },
    );
    c.text(
        label,
        716,
        665,
        25,
        true,
        if app.hover == Power { 0x152041 } else { fg },
    );
    c.rect([42., 722., 1348., 123.], 32., card);
    for x in [511., 927.] {
        c.rect([x, 746., 2., 78.], 1., line)
    }
    for (x, s) in [
        (188, tr("Gecikme", "Latency")),
        (666, tr("Süre", "Duration")),
        (1074, tr("Profil", "Profile")),
    ] {
        c.text(s, x, 767, 25, false, sub)
    }
    let secs = app.seconds();
    c.text(
        &app.ms.map_or("—".into(), |n| format!("{n} ms")),
        192,
        814,
        34,
        true,
        fg,
    );
    if app.history.len() > 1 {
        let pts: Vec<_> = app
            .history
            .iter()
            .enumerate()
            .map(|(i, n)| {
                (
                    260. + i as f32 * 130. / (app.history.len() - 1) as f32,
                    811. - (*n as f32).min(100.) * 0.34,
                )
            })
            .collect();
        c.path(&pts, 3., 0x554aff)
    }
    c.text(
        &format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60),
        710,
        814,
        34,
        true,
        fg,
    );
    c.text(
        [
            tr("Otomatik", "Automatic"),
            tr("Doğrudan", "Direct"),
            tr("Bölünmüş", "Split"),
        ][app.settings.profile],
        1115,
        814,
        33,
        true,
        fg,
    );
    c.path(&[(1240., 794.), (1250., 804.), (1260., 794.)], 3., fg);
    c.toggle(49., 881., app.settings.auto);
    c.text(
        tr("Otomatik bağlan", "Auto-connect"),
        240,
        907,
        25,
        false,
        fg,
    );
    let gear: Vec<_> = (0..=32)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            let r = if i % 4 < 2 { 15. } else { 12. };
            (1277. + r * a.cos(), 898. + r * a.sin())
        })
        .collect();
    c.path(&gear, 2.5, sub);
    c.circle(1277., 898., 6., sub);
    c.circle(1277., 898., 3.5, btn);
    c.text(tr("Ayarlar", "Settings"), 1351, 907, 25, false, fg);
    if app.panel {
        c.rect([348., 201., 736., 542.], 42., line);
        c.rect([350., 203., 732., 538.], 40., btn);
        c.text(tr("Ayarlar", "Settings"), 716, 291, 42, true, fg);
        for (y, label, value) in [
            (370, tr("Koyu tema", "Dark mode"), app.settings.dark),
            (
                470,
                tr("Hareketi azalt", "Reduce motion"),
                app.settings.reduce,
            ),
            (570, "English", en),
        ] {
            c.text(label, 565, y + 10, 29, false, fg);
            c.toggle(911., y as f32 - 17., value)
        }
        c.text(tr("Bitti", "Done"), 716, 686, 30, true, 0x5183ff);
    }
}
#[test]
fn modal_intercepts_power() {
    assert_eq!(hit(716., 299., false), Power);
    assert_ne!(hit(716., 299., true), Power)
}
