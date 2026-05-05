use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, CanvasRenderingContext2d, MouseEvent};
use std::f64;

#[wasm_bindgen(start)]
pub fn run() -> Result<(), JsValue> {
    // Inicializacion
    Ok(())
}

#[wasm_bindgen]
pub fn setup_canvas(canvas_id: &str) -> Result<(), JsValue> {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas = document.get_element_by_id(canvas_id).unwrap();
    let canvas: HtmlCanvasElement = canvas.dyn_into::<HtmlCanvasElement>()?;
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;

    // Closure that draws circles dynamically when moving mouse
    let closure = Closure::<dyn FnMut(_)>::new(move |event: MouseEvent| {
        let x = event.offset_x() as f64;
        let y = event.offset_y() as f64;

        let r = js_sys::Math::random() * 255.0;
        let g = js_sys::Math::random() * 255.0;
        let b = js_sys::Math::random() * 255.0;
        
        context.begin_path();
        context.arc(x, y, (js_sys::Math::random() * 30.0) + 10.0, 0.0, f64::consts::PI * 2.0).unwrap();
        context.set_fill_style(&JsValue::from_str(&format!("rgba({}, {}, {}, 0.7)", r as i32, g as i32, b as i32)));
        context.fill();
    });

    canvas.add_event_listener_with_callback("mousemove", closure.as_ref().unchecked_ref())?;
    
    // Click events clear the canvas!
    let canvas_clone = canvas.clone();
    let clear_closure = Closure::<dyn FnMut(_)>::new(move |_: MouseEvent| {
        let context = canvas_clone
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();
        context.clear_rect(0.0, 0.0, canvas_clone.width() as f64, canvas_clone.height() as f64);
    });
    canvas.add_event_listener_with_callback("click", clear_closure.as_ref().unchecked_ref())?;

    closure.forget();
    clear_closure.forget();

    Ok(())
}
