use crate::prelude::*;
use bevy::window::PrimaryWindow;

pub fn set_window_title(
    // we have to use `NonSend` here
    // windows: NonSend<WinitWindows>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let mut primary = windows.single_mut().unwrap();//.get_window(WindowId::primary()).unwrap();
    primary.title = "Colony".to_string();
}

pub fn set_window_maximized(
    mut primary_windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let mut p = primary_windows.single_mut().unwrap();
    p.set_maximized(true);
}