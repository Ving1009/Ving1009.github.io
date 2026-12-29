# V HUB Cinema (100% Rust WebAssembly)

Website phim tĩnh tối ưu cho trình duyệt Smart TV, máy tính và điện thoại — viết **100% bằng Rust** (bao gồm toàn bộ logic, giao diện, CSS và kho dữ liệu 62 phim / 6.553 tập) biên dịch sang WebAssembly (`wasm32-unknown-unknown`).

## Kiến trúc mã nguồn (`src/`)
- `src/lib.rs`: điểm khởi chạy WASM (`#[wasm_bindgen(start)]`), gắn stylesheet, mount giao diện và chạy unit test toàn vẹn dữ liệu.
- `src/movies_data.rs`: kho dữ liệu 62 phim / 6.553 tập lưu dạng tĩnh gọn trong Rust, khởi nạp trực tiếp không cần tải thêm file JS ngoài.
- `src/app.rs`: bộ điều khiển ứng dụng, sự kiện DOM, định tuyến URL (`?movie=`, `?season=`, `?episode=`, `?play=1`, `?q=`), quản lý lịch sử/yêu thích/nhập phim.
- `src/catalog.rs`: lọc nâng cao, sắp xếp, đếm tập logic theo phần và chuyển tập thông minh theo ngôn ngữ.
- `src/ai.rs` & `src/groq.rs`: tìm kiếm thông minh offline (hỗ trợ tiếng Việt không dấu, mood, tên phần) và kết nối Groq AI bất đồng bộ có timeout.
- `src/render.rs`, `src/template.rs`, `src/styles.rs`: dựng giao diện HTML, bảng màu Cinema/AMOLED và responsive TV/laptop/điện thoại hoàn toàn từ Rust.
- `src/remote.rs`: điều hướng không gian cho remote Smart TV và phím tắt bàn phím.
- `src/storage.rs`, `src/dom.rs`, `src/text.rs`, `src/models.rs`: lưu `localStorage`, tương tác `web-sys`/HLS.js, chuẩn hóa văn bản và mô hình dữ liệu.
- `pkg/`: bản biên dịch WebAssembly đã tối ưu (`vhub_wasm_bg.wasm` + loader `vhub_wasm.js`) phục vụ trực tiếp trên GitHub Pages và Vercel.

## Điều khiển Smart TV & Bàn phím
- `↑ ↓ ← →`: di chuyển focus (khi bật chế độ remote hoặc trên Smart TV). `OK/Enter`: chọn. `Back/Escape`: quay lại.
- Trong trình phát: `N` tập tiếp, `P` tập trước, `F` toàn màn hình, `Space/K` phát/tạm dừng.
- Với video nhúng: nút **"Điều khiển video"** chuyển focus vào iframe; nút **"Đã xem xong tập này"** kích hoạt đếm ngược 5 giây chuyển tập.

## Build từ mã nguồn Rust
```powershell
# Chạy toàn bộ unit test (gồm kiểm tra toàn vẹn 62 phim / 6.553 tập)
cargo test

# Biên dịch WebAssembly và tối ưu dung lượng
cargo build --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/vhub_wasm.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int pkg/vhub_wasm_bg.wasm -o pkg/vhub_wasm_bg.wasm
```
