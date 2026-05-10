# Aegis Railway Deployment Guide (v0.1 Alpha)

Railway is the most robust PaaS for high-performance Rust signaling. It handles large-scale WebSocket connections and persistent storage seamlessly.

---

## 1. One-Click Backend Setup (Railway)

1.  Go to [Railway.app](https://railway.app/).
2.  Click **New Project** > **Deploy from GitHub**.
3.  Select your repository: `nizrhm/aegis`.
4.  **Important:** Under **Settings** > **Region**, select **`asia-south1` (Mumbai)**. 🇮🇳
5.  Railway will automatically detect the **Dockerfile** in your root directory.

---

## 2. Connect Managed Redis

1.  In your Railway project dashboard, click **New** > **Database** > **Add Redis**.
2.  Railway will generate a `REDIS_URL` automatically.
3.  Go to your `aegis-dispatch` service settings.
4.  In the **Variables** tab, click **New Variable** > **Reference Service Variable**.
5.  Select `REDIS_URL` from the Redis service. 

---

## 3. Configure Port & Static Domain

1.  In the `aegis-dispatch` settings, set the **Port** variable to `8080`.
2.  Railway generates a public URL (e.g., `aegis-dispatch.up.railway.app`).
3.  Unlike Render, Railway's paid/trial services **do not sleep**. You do not need a heartbeat pinger for reliable production scale.

---

## 4. Final Android Update
Update the signaling URL in your Android project:

-   Production: `wss://aegis-dispatch.up.railway.app/ws`

**Aegis Messenger is now globally resilient on Railway!** 🚀
