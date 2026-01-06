# 🚀 Tauri Quick Start - Stock Keeper

## One-Command Setup

Everything is configured and ready to go!

---

## 🎯 Start Development

```bash
npm run tauri:dev
```

That's it! This command will:
1. ✅ Start the backend server (port 5000)
2. ✅ Start the Vite dev server (port 5173)  
3. ✅ Launch the Tauri desktop window
4. ✅ Load your Stock Keeper app

---

## ✅ What to Expect

When you run `npm run tauri:dev`:

1. **Terminal Output** - Shows backend and Tauri startup messages
2. **Vite Server** - Starts on `http://localhost:5173` (in background)
3. **Backend Server** - Starts on `http://localhost:5000` (in background)
4. **Tauri Window** - Opens automatically with the app
5. **Dashboard** - Shows products from your SQL Server database

### Verification Checklist:
- [ ] Tauri window opened successfully
- [ ] Dashboard page loaded
- [ ] Products are displayed from database
- [ ] No red error messages in console
- [ ] Backend terminal shows API requests

---

## 🏗️ Build for Windows

```bash
npm run tauri:build
```

This will:
1. ✅ Build the frontend (Vite)
2. ✅ Build the Tauri app (Rust)
3. ✅ Create Windows installers (MSI & NSIS)
4. ✅ Output: `.exe` file ready to distribute

**Location of built exe:**
```
src-tauri/target/release/bundle/msi/Stock Keeper.exe
src-tauri/target/release/bundle/nsis/Stock Keeper Installer.exe
```

---

## 📝 Key Commands

### Development
```bash
npm run tauri:dev                    # Start dev (backend + Tauri)
npm run dev                          # Just Vite frontend
npm run dev:backend                  # Just backend
npm run dev:full                     # Frontend + Backend (no Tauri)
```

### Building
```bash
npm run tauri:build                  # Build for Windows
npm run tauri:build:windows          # Build Windows x86_64 specifically
npm run build                        # Just build frontend
```

### Utilities
```bash
npm run lint                         # Check code
npm run preview                      # Preview built frontend
npm run backend:install              # Install backend dependencies
npm run backend:init-db              # Initialize database
```

### Testing
```bash
cd backend && node test-connection.js  # Test database
curl http://localhost:5000/api/health  # Test API
```

---

## 🔍 Troubleshooting

### "Backend refused connection"
```bash
# Check if SQL Server is running
cd backend && node test-connection.js

# If it fails, review SQL Server settings in:
# - backend/.env (credentials)
# - backend/ENV_CONFIG_GUIDE.md (detailed setup)
```

### "Port already in use"
```bash
# Port 5173 is in use? Vite will automatically use next port
# Port 5000 is in use? Change in backend/.env:
PORT=5001  # Or any available port
```

### "Tauri window won't open"
```bash
# Try running Tauri directly:
npx tauri dev

# Or restart the dev server:
npm run tauri:dev
```

### "No products showing"
1. Check database connection: `cd backend && node test-connection.js`
2. Check backend logs for API errors
3. Open browser dev tools: Right-click → Inspect
4. Check Network tab for failed requests

---

## 📚 Detailed Documentation

For comprehensive information, see:

- **Full Setup Guide:** `TAURI_INTEGRATION_SETUP.md`
- **Changes Made:** `TAURI_CHANGES_SUMMARY.md`
- **Database Config:** `backend/ENV_CONFIG_GUIDE.md`
- **API Reference:** `backend/API.md`

---

## 🎯 What's Configured

✅ **Frontend** - Vite + React on port 5173
✅ **Backend** - Express on port 5000  
✅ **Tauri** - Desktop app wrapping the frontend
✅ **Database** - SQL Server connection configured
✅ **CORS** - Backend allows Tauri connections
✅ **Scripts** - npm run commands ready to use
✅ **Icons** - App icons for Windows, macOS, Linux
✅ **Installer** - MSI & NSIS for Windows distribution

---

## 🚀 Next Steps

### Option 1: Start Development
```bash
npm run tauri:dev
# Then test creating/editing/deleting products
```

### Option 2: Build for Distribution
```bash
npm run tauri:build
# Then share the .exe with users
```

### Option 3: Web Development (no Tauri)
```bash
npm run dev:full
# Then open browser to http://localhost:5173
```

---

## 💡 Pro Tips

1. **Hot Reload** - Frontend changes reload automatically in Tauri window
2. **Backend Changes** - Restart backend for changes to take effect
3. **Console Errors** - Right-click in Tauri window → Inspect (opens dev tools)
4. **Building** - First build takes longer, subsequent builds are faster
5. **Distribution** - Share the .exe file; users don't need Node.js installed

---

## 🆘 Still Having Issues?

1. Check **`TAURI_INTEGRATION_SETUP.md`** - Comprehensive troubleshooting section
2. Check **`backend/ENV_CONFIG_GUIDE.md`** - Database troubleshooting
3. Check **`backend/SQL_SERVER_SETUP.md`** - SQL Server setup issues
4. Check terminal output for specific error messages
5. Try: `npm run tauri:dev --verbose` for more details

---

## ✨ Success!

Once `npm run tauri:dev` runs successfully, you have:

✅ A working desktop application
✅ Full access to your database
✅ Real-time hot reload for development  
✅ Production-ready Windows executable builder
✅ All source code in one project

Enjoy developing! 🎉

---

**Happy coding! 🚀**

For the complete integration details, see `TAURI_INTEGRATION_SETUP.md`
