# RustChrome Sync Server (Vercel + Upstash Redis)

Server đồng bộ dấu trang, thư mục và thứ tự thanh dấu trang giữa nhiều máy cho **RustChrome** (miễn phí 100%, không cần cài thêm package npm).

## Hướng dẫn Deploy lên Vercel (3 bước)

1. **Tạo Project trên Vercel**:
   - Đẩy thư mục `sync-server` lên một repo GitHub (hoặc deploy trực tiếp bằng Vercel CLI: `cd sync-server && npx vercel --prod`).
   - Nếu import cả repo `rustchrome` lên Vercel, chỉ cần chọn **Root Directory** là `sync-server`.

2. **Gắn Upstash Redis (Miễn phí)**:
   - Vào Project trên Vercel → tab **Storage** → **Create Database** → chọn **Upstash Redis** (gói Free).
   - Kết nối database đó vào Project → Vercel sẽ tự động thêm `KV_REST_API_URL` và `KV_REST_API_TOKEN` (hoặc `UPSTASH_REDIS_REST_URL` / `UPSTASH_REDIS_REST_TOKEN`).

3. **Thêm mã bí mật `SYNC_SECRET`**:
   - Vào **Settings → Environment Variables** → thêm biến:
     - Key: `SYNC_SECRET`
     - Value: một chuỗi bí mật do bạn tự đặt (ví dụ: `rustchrome-my-secret-2026`).
   - Bấm **Redeploy** một lần để nhận biến môi trường mới.

## Cấu hình trong RustChrome (ở cả 2 máy)

1. Mở trang **Dấu trang** (`rustchrome://bookmarks`).
2. Ở khung **Đồng bộ Cloud (Vercel)**:
   - **Sync URL**: `https://<ten-project-cua-ban>.vercel.app/api/sync`
   - **Mã bí mật**: nhập đúng giá trị `SYNC_SECRET` ở bước 3.
   - Tích chọn **Tự động đồng bộ** rồi bấm **Lưu & Đồng bộ ngay**.

