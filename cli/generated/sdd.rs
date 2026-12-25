#![allow(warnings, unconditional_panic)]
#![allow(nonstandard_style)]
#![cfg_attr(any(), rustfmt::skip)]

pub mod _module {
    pub use ::std::rc::Rc;
    pub use ::std::default::Default;

    pub struct _default {}

    impl _default {
        /// sdd.dfy(10,1)
        pub fn Clean(was: bool, now: bool, same: bool) -> bool {
            was == now && (!was || same)
        }
        /// sdd.dfy(37,1)
        pub fn Visit(done: bool, pending: bool) -> u8 {
            if done {
                1 as u8
            } else {
                if pending {
                    2 as u8
                } else {
                    0 as u8
                }
            }
        }
        /// sdd.dfy(50,1)
        pub fn MissingSource(inv: bool, frozen: bool, linked: bool) -> bool {
            !linked && (inv || !frozen)
        }
        /// sdd.dfy(56,1)
        pub fn TestGap(inv: bool, linked: bool, shared: bool) -> u8 {
            if inv {
                0 as u8
            } else {
                if !linked {
                    1 as u8
                } else {
                    if shared {
                        2 as u8
                    } else {
                        0 as u8
                    }
                }
            }
        }
        /// sdd.dfy(70,1)
        pub fn Witness(target: bool, named: bool, failed: bool, related: bool) -> bool {
            failed && related && (target || named)
        }
        /// sdd.dfy(82,1)
        pub fn RuleLoss(present: bool, inv: bool, same: bool) -> bool {
            !present || inv && !same
        }
        /// merge.dfy(7,1)
        pub fn MatchRow(left: bool, right: bool, equal: bool) -> bool {
            !left && !right && equal
        }
        /// merge.dfy(24,1)
        pub fn NextChange(a: u64, b: u64, n: u64, m: u64, cmp: &Rc<dyn ::std::ops::Fn(&u64, &u64) -> (bool, bool, bool)>) -> (u64, u64, bool, bool) {
            let mut i: u64 = <u64 as Default>::default();
            let mut j: u64 = <u64 as Default>::default();
            let mut takeOld: bool = <bool as Default>::default();
            let mut takeNew: bool = <bool as Default>::default();
            let mut _rhs0: u64 = a;
            let mut _rhs1: u64 = b;
            i = _rhs0;
            j = _rhs1;
            while i < n && j < m {
                let mut __let_tmp_rhs0: (bool, bool, bool) = cmp(&i, &j);
                let mut left: bool = __let_tmp_rhs0.0.clone();
                let mut right: bool = __let_tmp_rhs0.1.clone();
                let mut equal: bool = __let_tmp_rhs0.2.clone();
                if !_default::MatchRow(left, right, equal) {
                    let mut _rhs2: u64 = i;
                    let mut _rhs3: u64 = j;
                    let mut _rhs4: bool = left || !right;
                    let mut _rhs5: bool = !left;
                    i = _rhs2;
                    j = _rhs3;
                    takeOld = _rhs4;
                    takeNew = _rhs5;
                    return (
                            i,
                            j,
                            takeOld,
                            takeNew
                        );
                };
                let mut _rhs6: u64 = i + 1;
                let mut _rhs7: u64 = j + 1;
                i = _rhs6;
                j = _rhs7;
            };
            let mut _rhs8: u64 = i;
            let mut _rhs9: u64 = j;
            let mut _rhs10: bool = i < n;
            let mut _rhs11: bool = j < m;
            i = _rhs8;
            j = _rhs9;
            takeOld = _rhs10;
            takeNew = _rhs11;
            return (
                    i,
                    j,
                    takeOld,
                    takeNew
                );
        }
        /// lock.dfy(5,1)
        pub fn Selected(full: bool, declared: bool, spec: bool, local: bool) -> bool {
            full || declared || spec && local
        }
        /// lock.dfy(18,1)
        pub fn Hex(b: u8) -> bool {
            (48 as u8) <= b && b <= 57 as u8 || (97 as u8) <= b && b <= 102 as u8
        }
        /// lock.dfy(26,1)
        pub fn Component(i: u64, n: u64, at: &Rc<dyn ::std::ops::Fn(&u64) -> u8>) -> bool {
            i < n && at(&i) != 47 as u8 && (at(&i) != 46 as u8 || i + 1 < n && at(&(i + 1)) != 47 as u8 && (at(&(i + 1)) != 46 as u8 || i + 2 < n && at(&(i + 2)) != 47 as u8))
        }
        /// lock.dfy(39,1)
        pub fn SafeByte(i: u64, n: u64, at: &Rc<dyn ::std::ops::Fn(&u64) -> u8>) -> bool {
            at(&i) != 0 as u8 && at(&i) != 13 as u8 && (at(&i) != 47 as u8 || _default::Component(i + 1, n, at))
        }
        /// lock.dfy(47,1)
        pub fn ValidRow(width: u64, expected: u64, _hash: &Rc<dyn ::std::ops::Fn(&u64) -> u8>, n: u64, path: &Rc<dyn ::std::ops::Fn(&u64) -> u8>, reserved: bool, increasing: bool) -> bool {
            let mut valid: bool = <bool as Default>::default();
            if reserved || !increasing || width != expected || width != 40 && width != 64 || !_default::Component(0, n, path) {
                valid = false;
                return valid;
            };
            let mut i: u64 = 0;
            while i < width {
                if !_default::Hex(_hash(&i)) {
                    valid = false;
                    return valid;
                };
                i = i + 1;
            };
            i = 0;
            while i < n {
                if !_default::SafeByte(i, n, path) {
                    valid = false;
                    return valid;
                };
                i = i + 1;
            };
            valid = true;
            return valid;
        }
        /// review.dfy(3,1)
        pub fn LostClause(was: bool, current: bool, guarantee: bool, precondition: bool) -> bool {
            was != current && (if was {
                    guarantee
                } else {
                    precondition
                })
        }
        /// review.dfy(16,1)
        pub fn Removed(was: bool, current: bool) -> bool {
            was && !current
        }
        /// dependencies.dfy(6,1)
        pub fn NextDependency(start: u64, n: u64, state: &Rc<dyn ::std::ops::Fn(&u64) -> u8>) -> (u64, u8) {
            let mut _r0 = start;
            let mut _r1 = n;
            let mut _r2 = state.clone();
            'TAIL_CALL_START: loop {
                let start = _r0;
                let n = _r1;
                let state = _r2;
                if start == n {
                    return (
                            n,
                            1 as u8
                        );
                } else {
                    if (&state)(&start) == 1 as u8 {
                        let mut _in0: u64 = start + 1;
                        let mut _in1: u64 = n;
                        let mut _in2: Rc<dyn ::std::ops::Fn(&u64) -> u8> = state.clone();
                        _r0 = _in0;
                        _r1 = _in1;
                        _r2 = _in2.clone();
                        continue 'TAIL_CALL_START;
                    } else {
                        return (
                                start,
                                (&state)(&start)
                            );
                    }
                }
            }
        }
    }
}