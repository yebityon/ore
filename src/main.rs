use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowAttributes},
};

// width/height for macOS/iOS
use core_graphics_types::geometry::CGSize;
use metal::{Device, MTLPixelFormat, MetalLayer, foreign_types::ForeignTypeRef};
use objc2::{msg_send, runtime::AnyObject};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[derive(Default)]
struct App {
    window: Option<Window>,
    metal: Option<MetalState>,
}

struct MetalState {
    device: metal::Device,
    layer: metal::MetalLayer,
}

fn connect_metal(window: &Window) -> MetalState {
    let device = Device::system_default().expect("Metal device not found");

    let layer = MetalLayer::new();
    layer.set_device(&device);
    // MetalLayer が作る描画先テクスチャのピクエセル形式を指定
    layer.set_pixel_format(MTLPixelFormat::BGRA8Unorm);
    // 表示タイミングをCore Animationのtransactionに同期させるかの設定
    // Core Animation: Appleの画面レイヤー合成システム
    // Core AnimationのLayer更新タイミングに合わせて表示する
    layer.set_presents_with_transaction(false);

    // trueにするとこの texture は画面に描くレンダーターゲット専用
    // falseにするとより広い用途(shader, compute, blit)で使える
    layer.set_framebuffer_only(true);


    // inner size -> windowの内側のサイズ
    let size = window.inner_size();
    layer.set_drawable_size(CGSize::new(size.width as f64, size.height as f64));
    // handleはクロスプラットフォーム向けのウィンドウハンドルを抽象化したもの
    let handle = window.window_handle().expect("Failed to get window handle");

    // で、その抽象化したプラットフォームからAppleのNSViewを取得し、それにMetalLayerを設定する
    let RawWindowHandle::AppKit(appkit_handle) = handle.as_raw() else {
        panic!("Unsupported window handle type");
    };

    // objc2の生ポインタを直接扱う
    unsafe {
        let ns_view = appkit_handle.ns_view.as_ptr() as *mut AnyObject;
        let metal_layer = layer.as_ref().as_ptr() as *mut AnyObject;

        let _: () = msg_send![ns_view, setWantsLayer: true];
        let _: () = msg_send![ns_view, setLayer: metal_layer];
    }

    MetalState { device, layer}
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // resumed might be called multiple times, so we only create the window once
        if self.window.is_some() {
            return;
        }
        let attrs = WindowAttributes::default()
            .with_title("Metal Triangle")
            .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0));
        let window = event_loop
            .create_window(attrs)
            .expect("Failed to create window");
        let metal = connect_metal(&window);

        self.metal = Some(metal);
        self.window = Some(window);
        // MARK: the first call of request_redraw is implicit called without following the window creation.
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }

    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        evnet: WindowEvent,
    ) {
        // check if the window exists
        let Some(window) = self.window.as_ref() else {
            return;
        };
        // the app may have multiple windows, so we only handle events for the main window
        if window.id() != _window_id {
            return;
        }
        match evnet {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                // println!("draw frame");
                window.request_redraw();
            }
            WindowEvent::Resized(size) => {
                println!("resized: {} x {}", size.width, size.height);
                if let Some(metal) = self.metal.as_ref() {
                    metal.layer.set_drawable_size(CGSize::new(size.width as f64, size.height as f64));
                }
                window.request_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("failed to run app");
}
