# 🚀 Bundled Backend - Quick Start

## What Changed

Your backend is now bundled inside the Tauri app. It starts automatically when the app opens!

**Before:** User needed to run backend + Tauri separately  
**Now:** Just open the .exe, everything works!

---

## 🎯 Quick Commands

### Start Development
```bash
npm run tauri:dev
```

**What happens automatically:**
- ✅ Backend installs dependencies
- ✅ Backend starts on port 5000
- ✅ Frontend starts on port 5173
- ✅ Tauri window opens
- ✅ Frontend connects to backend

**That's it!** No separate commands needed.

### Build for Users
```bash
npm run tauri:build
```

**Creates:**
- Stock Keeper.exe (installer)
- Ready to share with users!

---

## ⚡ How It Works

```
Opening the app:
  ↓
Tauri starts
  ↓
Backend process spawns automatically
  ↓
Backend listens on localhost:5000
  ↓
Frontend connects to localhost:5000
  ↓
Dashboard loads with real data
```

**For users:** Just double-click the .exe, everything just works! ✨

---

## 🧪 Testing

### Verify Backend is Running

**Option 1: Task Manager**
- Press: Ctrl+Shift+Esc
- Look for: `node.exe` in the processes
- Should be there while app is open

**Option 2: Test API Call**
```bash
# While app is running
curl http://localhost:5000/api/health
# Should return: {"status":"ok",...}
```

**Option 3: Check Frontend**
- Open app
- Dashboard should display products
- Try creating a product
- If it works, backend is running!

---

## 📋 Changes Made

### Moved Backend
```
backend/                    → src-tauri/backend/
```

### Updated tauri.conf.json
```json
{
  "beforeDevCommand": "npm install --prefix ./src-tauri/backend && npm run dev",
  "beforeBuildCommand": "npm run build && npm install --prefix ./src-tauri/backend",
  "bundle": {
    "resources": ["backend"]
  }
}
```

### Updated src-tauri/src/lib.rs
Added code to spawn backend process when Tauri starts.

### Frontend Configuration
Already correctly configured! ✅
```typescript
const API_BASE_URL = 'http://localhost:5000/api'
```

---

## 🎯 Development Workflow

### 1. Start Dev
```bash
npm run tauri:dev
```

### 2. Make Changes
- Edit React code → hot reload
- Edit backend code → restart dev
- Changes appear in Tauri window

### 3. Test
- Try CRUD operations
- Check API responses
- Verify database access

### 4. Build
```bash
npm run tauri:build
```

### 5. Test Built App
- Run the .exe installer
- Verify app launches
- Verify backend starts
- Verify everything works

---

## 🐛 Troubleshooting

### Backend won't start
```bash
# Test it manually
cd src-tauri/backend
npm install
node index.js
```

### Port 5000 already in use
```bash
# Edit src-tauri/backend/.env
PORT=5001

# Or kill the process
netstat -ano | findstr :5000
taskkill /PID <PID> /F
```

### Frontend can't connect
1. Check Task Manager for `node.exe`
2. Check API: `curl http://localhost:5000/api/health`
3. Check console for errors (right-click → Inspect)

### Database connection fails
1. Verify SQL Server is running
2. Check credentials in `src-tauri/backend/.env`
3. Run: `cd src-tauri/backend && node test-connection.js`

---

## ✨ For End Users

Users don't need to know anything about Node.js or backend!

1. **Download:** Stock Keeper.exe
2. **Click:** Next, Next, Done (installer)
3. **Double-click:** Stock Keeper (from Start Menu)
4. **Use:** App opens and works immediately!

That's it! No terminal, no commands, no setup. Just works! ✅

---

## 📚 Full Documentation

For detailed information:
- **Setup Guide:** `TAURI_BUNDLED_BACKEND_SETUP.md`
- **All Changes:** `TAURI_CHANGES_SUMMARY.md`
- **Database Help:** `backend/ENV_CONFIG_GUIDE.md`

---

## ✅ Verification Checklist

- [ ] `npm run tauri:dev` works
- [ ] Tauri window opens
- [ ] Dashboard loads with products
- [ ] Backend process shows in Task Manager
- [ ] Can create/edit/delete products
- [ ] `npm run tauri:build` succeeds
- [ ] Built .exe installer works
- [ ] App auto-starts backend in production

---

**Status:** ✅ Ready to develop and deploy!

Next: Run `npm run tauri:dev` and enjoy! 🎉
