//! Exo (README-exo.md): where a menu goes on the screen. Only numbers, so that it can be tested everywhere.

/// Left, top, right, bottom.
pub type Area = (i32, i32, i32, i32);

/// `at`: where it should begin; `size`: as large as it would like to be; `area`: the screen without the taskbar. `inside_of`: left edge and width of the menu it belongs to.
/// `cursor`: where the mouse is: an entry must not lie below it when the menu had to move, or letting the button go would choose it.
/// Returns left, top, width, height. What does not fit even then is scrolled by the menu itself.
pub fn spot(at: (i32, i32), size: (i32, i32), area: Area, inside_of: Option<(i32, i32)>, cursor: (i32, i32)) -> (i32, i32, i32, i32) {
    let (left, top, right, bottom) = area;
    let (w, h) = (size.0.min(right - left), size.1.min(bottom - top));
    let (mut x, mut y) = at;
    if let Some((its_left, its_width)) = inside_of {
        if x + w > right {
            // On the other side, over that menu by the same bit.
            let other = its_left - w + (its_left + its_width - at.0);
            x = if other >= left { other } else { right - w };
        }
        return (x.max(left), y.min(bottom - h).max(top), w, h);
    }
    if y + h > bottom {
        y = if at.1 - h >= top { at.1 - h } else { bottom - h };
    }
    let aside = x + w > right;
    if aside {
        x = right - w;
    }
    (x, y) = (x.max(left), y.max(top));
    let below_the_mouse = |x: i32, y: i32| (x..x + w).contains(&cursor.0) && (y..y + h).contains(&cursor.1);
    if (x, y) != at && below_the_mouse(x, y) {
        let (above, before, after) = ((x, cursor.1 - h), (cursor.0 - w, y), (cursor.0 + 1, y));
        let ways = if aside { [before, above, after] } else { [above, before, after] };
        let free = |one: &(i32, i32)| one.0 >= left && one.0 + w <= right && one.1 >= top && one.1 + h <= bottom && !below_the_mouse(one.0, one.1);
        if let Some(found) = ways.into_iter().find(free) {
            (x, y) = found;
        }
    }
    (x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::spot;

    const SCREEN: super::Area = (0, 0, 1920, 1040);

    #[test]
    fn where_there_is_room_it_stays() {
        assert_eq!(spot((300, 200), (250, 500), SCREEN, None, (305, 190)), (300, 200, 250, 500));
        // Also outside of the window of the program: nobody asks for that here. And on a second screen at the left.
        assert_eq!(spot((-900, 200), (250, 500), (-1920, 0, 0, 1080), None, (0, 0)), (-900, 200, 250, 500));
    }

    #[test]
    fn at_the_lower_edge_it_opens_upwards() {
        assert_eq!(spot((300, 900), (250, 500), SCREEN, None, (300, 900)), (300, 400, 250, 500));
        // The menu of a bar: the mouse is on the bar, so it goes above the mouse.
        assert_eq!(spot((300, 900), (250, 500), SCREEN, None, (320, 885)), (300, 385, 250, 500));
        // No room above either: as low as possible, beside the mouse.
        assert_eq!(spot((300, 600), (250, 900), SCREEN, None, (300, 600)), (50, 140, 250, 900));
    }

    #[test]
    fn at_the_right_edge_it_goes_before_the_mouse() {
        assert_eq!(spot((1800, 200), (250, 500), SCREEN, None, (1800, 200)), (1550, 200, 250, 500));
        // The menu of a bar is only pushed: the mouse is not below it.
        assert_eq!(spot((1800, 200), (250, 500), SCREEN, None, (1810, 190)), (1670, 200, 250, 500));
    }

    #[test]
    fn higher_than_the_screen_it_is_cut_and_scrolled() {
        let (_, y, _, h) = spot((300, 200), (250, 3000), SCREEN, None, (300, 200));
        assert_eq!((y, h), (0, 1040));
    }

    #[test]
    fn a_menu_inside_a_menu() {
        // Over the other one by 14: it begins at 536 of a menu from 300 to 550.
        assert_eq!(spot((536, 300), (200, 100), SCREEN, Some((300, 250)), (500, 310)), (536, 300, 200, 100));
        assert_eq!(spot((1836, 300), (200, 100), SCREEN, Some((1600, 250)), (1700, 310)), (1414, 300, 200, 100));
        assert_eq!(spot((536, 1000), (200, 100), SCREEN, Some((300, 250)), (500, 1010)), (536, 940, 200, 100));
    }
}
