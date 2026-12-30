use gpui_kit::component::button::*;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;

pub struct HelloWorld {
    input_state: Entity<InputState>,
    input_state2: Entity<InputState>,
}

impl HelloWorld {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input_state = cx.new(|cx| InputState::new(window, cx));
        let input_state2 = cx.new(|cx| InputState::new(window, cx));

        Self {
            input_state,
            input_state2,
        }
    }
}
fn llamar_hola_mundo() {
    println!("AAAAAAAA");
}

impl Render for HelloWorld {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let input = self.input_state.clone();
        let input2 = self.input_state2.clone();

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
                    .on_click(|_, _, _| {
                        // println!("Hola mundo");
                        llamar_hola_mundo();
                    }),
            )
            .child(
                Button::new("read")
                    .label("Leer input")
                    .on_click(move |_, _, cx| {
                        println!("Contenido del input: {}", input.read(cx).value());
                    }),
            )
            .child(
                Button::new("read2")
                    .label("Leer input de abajo")
                    .on_click(move |_, _, cx| {
                        println!("Contenido del input: {}", input2.read(cx).value());
                    }),
            )
            .child(Input::new(&self.input_state))
            .child(Input::new(&self.input_state2))
    }
}

fn main() {
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);

        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| HelloWorld::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
