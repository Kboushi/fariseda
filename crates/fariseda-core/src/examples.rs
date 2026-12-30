//! Built-in example projects for FarisEDA.

use crate::library::make_footprint;
use crate::model::{new_id, Board, Net, Rules, Track, Via};

fn add_track(b: &mut Board, layer: &str, width: f64, x1: f64, y1: f64, x2: f64, y2: f64, net: &str) {
    b.tracks.push(Track {
        id: new_id(),
        layer: layer.to_string(),
        width,
        x1,
        y1,
        x2,
        y2,
        net: Some(net.to_string()),
    });
}

/// A small 2-layer board: 5 V header, decoupling cap, resistor and LED.
pub fn led_blinker() -> Board {
    let mut b = Board {
        name: "LED Blinker".to_string(),
        outline: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]],
        rules: Rules::default(),
        ..Board::default()
    };
    let vcc = new_id();
    let led = new_id();
    let gnd = new_id();
    b.nets = vec![
        Net {
            id: vcc.clone(),
            name: "VCC".to_string(),
            pads: Vec::new(),
        },
        Net {
            id: led.clone(),
            name: "LED".to_string(),
            pads: Vec::new(),
        },
        Net {
            id: gnd.clone(),
            name: "GND".to_string(),
            pads: Vec::new(),
        },
    ];

    let mut j1 = make_footprint("PinHeader_1x02", Some("J1"), 5.0, 10.0, 90, "top");
    j1.value = "Power".to_string();
    let mut c1 = make_footprint("C_0603", Some("C1"), 16.0, 17.0, 0, "top");
    c1.value = "100nF".to_string();
    let mut r1 = make_footprint("R_0805", Some("R1"), 16.0, 9.0, 0, "top");
    r1.value = "330R".to_string();
    let mut d1 = make_footprint("LED_0603", Some("D1"), 26.0, 9.0, 0, "top");
    d1.value = "Red LED".to_string();
    let (j1_id, c1_id, r1_id, d1_id) = (j1.id.clone(), c1.id.clone(), r1.id.clone(), d1.id.clone());
    b.footprints = vec![j1, c1, r1, d1];

    b.set_pad_net(&j1_id, "1", Some(&vcc));
    b.set_pad_net(&j1_id, "2", Some(&gnd));
    b.set_pad_net(&c1_id, "1", Some(&vcc));
    b.set_pad_net(&c1_id, "2", Some(&gnd));
    b.set_pad_net(&r1_id, "1", Some(&vcc));
    b.set_pad_net(&r1_id, "2", Some(&led));
    b.set_pad_net(&d1_id, "1", Some(&led));
    b.set_pad_net(&d1_id, "2", Some(&gnd));

    let w = 0.3;
    // VCC on top copper: J1.1 -> R1.1 -> C1.1
    add_track(&mut b, "F.Cu", w, 5.0, 8.73, 14.73, 8.73, &vcc);
    add_track(&mut b, "F.Cu", w, 14.73, 8.73, 15.0, 9.0, &vcc);
    add_track(&mut b, "F.Cu", w, 15.0, 9.0, 15.0, 16.8, &vcc);
    add_track(&mut b, "F.Cu", w, 15.0, 16.8, 15.2, 17.0, &vcc);

    // LED drive on top copper: R1.2 -> D1.1
    add_track(&mut b, "F.Cu", w, 17.0, 9.0, 25.2, 9.0, &led);

    // GND: J1.2 -> via -> bottom -> via -> C1.2 ; -> bottom -> via -> D1.2
    add_track(&mut b, "F.Cu", w, 5.0, 11.27, 5.0, 14.5, &gnd);
    b.vias.push(Via {
        id: new_id(),
        x: 5.0,
        y: 14.5,
        diameter: 0.6,
        drill: 0.3,
        net: Some(gnd.clone()),
    });
    add_track(&mut b, "B.Cu", w, 5.0, 14.5, 18.2, 14.5, &gnd);
    add_track(&mut b, "B.Cu", w, 18.2, 14.5, 18.2, 17.0, &gnd);
    b.vias.push(Via {
        id: new_id(),
        x: 18.2,
        y: 17.0,
        diameter: 0.6,
        drill: 0.3,
        net: Some(gnd.clone()),
    });
    add_track(&mut b, "F.Cu", w, 16.8, 17.0, 18.2, 17.0, &gnd);
    add_track(&mut b, "B.Cu", w, 18.2, 17.0, 20.8, 17.0, &gnd);
    add_track(&mut b, "B.Cu", w, 20.8, 17.0, 26.8, 11.0, &gnd);
    b.vias.push(Via {
        id: new_id(),
        x: 26.8,
        y: 11.0,
        diameter: 0.6,
        drill: 0.3,
        net: Some(gnd.clone()),
    });
    add_track(&mut b, "F.Cu", w, 26.8, 11.0, 26.8, 9.0, &gnd);
    b
}

pub fn blank_board(width: f64, height: f64, name: &str) -> Board {
    Board {
        name: name.to_string(),
        outline: vec![[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]],
        ..Board::default()
    }
}
