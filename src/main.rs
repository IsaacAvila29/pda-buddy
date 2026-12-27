use gpui_kit::component::button::*;
use gpui_kit::component::*;
use gpui_kit::component::label::Label;
use gpui_kit::*;
use gpui_kit::component::input::{Input, InputState};


pub struct HelloWorld{
};

impl Render for HelloWorld {
  
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
      
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(Label::new("Hello, World!"))
            .child(
                Button::new("ok")
                    .primary()
                    .label("Let's Go!")
                    .on_click(|_, _, _| println!("Clicked!")),
            )
            .child(
              Input::new(cx.new(|cx| InputState::new(window, cx)))
            )
            
    }
}

fn main() {
    gpui_kit::application().run(move |cx| {
        // This must be called before using any GPUI Component features.
        gpui_kit::init(cx);

        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| HelloWorld)
        })
        .detach_and_log_err(cx);
    });
}