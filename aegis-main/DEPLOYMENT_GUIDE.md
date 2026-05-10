# Aegis Cloud Deployment Guide — Render

## Step 1: Create a Render account
1. Go to [render.com](https://render.com) and sign up with your GitHub account.

## Step 2: Create a new Web Service
1. Click **New +** → **Web Service**
2. Connect your GitHub repo: `nizrhm/aegis`
3. Configure these settings:

| Setting | Value |
|---------|-------|
| **Name** | `aegis-dispatch` |
| **Region** | Singapore (closest to India) |
| **Runtime** | Docker |
| **Dockerfile Path** | `./Dockerfile` |
| **Instance Type** | Free |

## Step 3: Set Environment Variables
In the **Environment** tab, add:

| Key | Value |
|-----|-------|
| `PORT` | `8080` |
| `REDIS_URL` | *(paste your Upstash Redis URL — see Step 4)* |
| `SCYLLA_URL` | *(leave empty for now — stories will be added later)* |

## Step 4: Get a free Redis (Upstash)
1. Go to [console.upstash.com](https://console.upstash.com)
2. Create a **Redis** database (Free tier: 256MB, 500K commands/month)
3. Copy the **Redis URL** (looks like `redis://default:PASSWORD@ENDPOINT:6379`)
4. Paste it as `REDIS_URL` in your Render environment variables

## Step 5: Keep-Alive Ping (prevents free tier sleep)
1. Go to [uptimerobot.com](https://uptimerobot.com)
2. Create HTTP monitor: `https://aegis-dispatch.onrender.com/healthz`
3. Interval: **5 minutes**

## Step 6: Update Android app
Change your WebSocket URL to:
```
wss://aegis-dispatch.onrender.com/ws
```

---

> **Note:** The free tier on Render spins down after 15 min of inactivity.
> The UptimeRobot ping keeps it warm. First request after sleep takes ~30s.
> For production, upgrade to the Starter plan ($7/mo) for always-on.
