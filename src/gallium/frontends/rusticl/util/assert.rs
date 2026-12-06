// Copyright 2022 Red Hat.
// SPDX-License-Identifier: GPL-3.0-or-later

#[macro_export]
macro_rules! static_assert {
    ($($tt:tt)*) => {
        const _: () = assert!($($tt)*);
    }
}
