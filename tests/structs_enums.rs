use rust_bootcamp_part1::*;

#[test]
fn structs_enums_methods() {
    let a = Point { x: 0.0, y: 0.0 };
    let b = Point { x: 3.0, y: 4.0 };
    assert!((a.distance_to(&b) - 5.0).abs() < 1e-9);

    let c = Shape::Circle {
        center: Point::origin(),
        radius: 2.0,
    };

    let r = Shape::Rect {
        top_left: Point::origin(),
        w: 3.0,
        h: 4.0,
    };

    let pi = std::f64::consts::PI;
    assert!((c.area() - (pi * 4.0)).abs() < 1e-9);
    assert!((r.area() - 12.0).abs() < 1e-9);
}

#[test]
fn point_distance_works() {
    let p1 = Point { x: 0.0, y: 0.0 };
    let p2 = Point { x: 3.0, y: 4.0 };

    assert_eq!(p1.distance_to(&p2), 5.0);
}

#[test]
fn shape_area_works() {
    let circle = Shape::Circle {
        center: Point::origin(),
        radius: 2.0,
    };

    let rect = Shape::Rect {
        top_left: Point::origin(),
        w: 4.0,
        h: 3.0,
    };

    assert!((circle.area() - 4.0 * std::f64::consts::PI).abs() < 0.0001);
    assert_eq!(rect.area(), 12.0);
}

#[test]
fn triangle_area_works() {
    let triangle = Shape::Triangle {
        a: Point { x: 0.0, y: 0.0 },
        b: Point { x: 4.0, y: 0.0 },
        c: Point { x: 0.0, y: 3.0 },
    };

    assert_eq!(triangle.area(), 6.0);
}
