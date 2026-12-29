# V HUB Cinema (100% Rust WebAssembly)

Website xem phim tĩnh tối ưu cho Smart TV, máy tính và điện thoại — viết **100% bằng Rust** (toàn bộ logic, giao diện, CSS, icon SVG và kho 62 phim / 6.553 tập) biên dịch sang WebAssembly (`wasm32-unknown-unknown`).

## Điểm nổi bật UI/UX
- **Thiết kế Dark Cinema OLED + Play Crimson:** bảng màu tối bảo vệ mắt, nút hành động nổi bật độ tương phản cao (WCAG AA), hỗ trợ chuyển nhanh chế độ nền đen thuần OLED (`AMOLED`).
- **Hero-Centric & Poster Cards chuẩn nền tảng streaming:** thanh điều hướng dính kính mờ gọn gàng tích hợp tìm kiếm tức thì (phím tắt `/`), hero banner toàn chiều rộng có nút chuyển phim nổi bật, thẻ phim tỷ lệ 2:3 hiển thị điểm số, số tập logic và thanh tiến độ xem.
- **100% SVG Vector Icons:** thay thế hoàn toàn ký tự emoji/dingbat bằng bộ icon vector đồng nhất.
- **Điều khiển Smart TV & Bàn phím:** `↑ ↓ ← →` chọn (chế độ remote), `OK/Enter` mở, `Back/Escape` quay lại, `/` tìm kiếm, `R` chọn phim ngẫu nhiên; trong trình phát: `N`/`P` chuyển tập, `F` toàn màn hình, `Space`/`K` phát/tạm dừng.

## Kiến trúc mã nguồn (`src/`)
- `src/lib.rs`: điểm khởi chạy WASM (`#[wasm_bindgen(start)]`) và unit test.
- `src/movies_data.rs`: kho dữ liệu 62 phim / 6.553 tập lưu dạng bảng tĩnh trong Rust.
- `src/app.rs`: bộ điều khiển ứng dụng, định tuyến URL, trình phát, quản lý lịch sử/yêu thích/nhập phim.
- `src/catalog.rs` & `src/search.rs`: lọc nâng cao, sắp xếp, tìm kiếm tiếng Việt không dấu theo ranh giới từ, đếm tập logic và chuyển tập theo ngôn ngữ.
- `src/styles.rs`, `src/template.rs`, `src/render.rs`, `src/icons.rs`: hệ thống token CSS, giao diện HTML và icon vector SVG.
- `src/remote.rs`, `src/dom.rs`, `src/storage.rs`, `src/text.rs`, `src/models.rs`: điều hướng TV, tương tác DOM/HLS.js và lưu trữ `localStorage`.

## Build từ mã nguồn Rust
```powershell
cargo test
cargo build --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/vhub_wasm.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals pkg/vhub_wasm_bg.wasm -o pkg/vhub_wasm_bg.wasm
```
