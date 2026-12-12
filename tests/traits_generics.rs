use rust_bootcamp_part1::*;

#[test]
fn furthest_generic() {
    let pts = [
        Point { x: 1.0, y: 1.0 },
        Point { x: -5.0, y: 0.0 },
        Point { x: 2.0, y: 2.0 },
    ];

    let res = furthest_from_origin(&pts).unwrap();
    assert_eq!(*res, Point { x: -5.0, y: 0.0 });

    let tuples = [(0.0, 1.0), (3.0, 4.0), (2.0, 0.0)];
    let res2 = furthest_from_origin(&tuples).unwrap();
    assert_eq!(*res2, (3.0, 4.0));
}

// additional
#[test]
fn min_by_key_works() {
    let numbers = [8, 3, 10, 1, 5];

    let smallest = min_by_key(&numbers, |n| *n);

    assert_eq!(smallest, Some(&1));
}

#[test]
fn min_by_key_empty_list() {
    let numbers: [i32; 0] = [];

    let smallest = min_by_key(&numbers, |n| *n);

    assert_eq!(smallest, None);
}
