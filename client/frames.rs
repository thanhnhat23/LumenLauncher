use std::cell::RefCell;
#[derive(Clone)]
struct Frames {
    data: [i64; 256],
    pos: usize,
}
impl Frames {
    fn add(&mut self, ns: i64) -> i64 {
        self.data[self.pos] = ns;
        self.pos += 1;
        if self.pos < 256 {
            return 0;
        }
        self.pos = 0;
        // nearest rank ceil(0.99 * 256) = 254
        *self.data.select_nth_unstable(253).1
    }
}
thread_local! {static WINDOW:RefCell<Frames>=const{RefCell::new(Frames{data:[0;256],pos:0})};}
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_lumen_FrameMeter_sample(
    _: *mut core::ffi::c_void,
    _: *mut core::ffi::c_void,
    ns: i64,
) -> i64 {
    WINDOW.with(|w| w.borrow_mut().add(ns))
}
#[test]
fn percentile() {
    let mut f = Frames {
        data: [0; 256],
        pos: 0,
    };
    for _ in 0..3 {
        for n in 1..=256 {
            assert_eq!(f.add(n), if n == 256 { 254 } else { 0 });
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_lumen_FrameMeter_batch(
    _: *mut core::ffi::c_void,
    _: *mut core::ffi::c_void,
    a: i64,
    b: i64,
    c: i64,
    d: i64,
    e: i64,
    f: i64,
    g: i64,
    h: i64,
) -> i64 {
    WINDOW.with(|w| {
        let mut data = w.borrow_mut();
        let mut result = 0;
        for ns in [a, b, c, d, e, f, g, h] {
            result += data.add(ns)
        }
        result
    })
}
