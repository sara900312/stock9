# Tauri Integration Setup Guide

## ✅ Integration Complete

Your Stock Keeper project has been successfully integrated with Tauri! This guide explains what has been set up and how to use it.

---

## 📋 What Was Set Up

### 1. **Tauri Project Structure** (`src-tauri/`)
- **tauri.conf.json**: Main Tauri configuration
- **Cargo.toml**: Rust dependencies
- **src/main.rs & src/lib.rs**: Rust entry points
- **icons/**: Application icons (already generated for Windows, macOS, Linux)
- **capabilities/default.json**: Security permissions

### 2. **Frontend Configuration**
- **vite.config.ts**: Updated to use Vite port 5173 (Tauri compatible)
- **src/services/api.ts**: Already configured to connect to backend API
- **Environment**: VITE_API_URL defaults to `http://localhost:5000/api`

### 3. **Backend Configuration**
- **backend/index.js**: CORS updated to allow Tauri app connections
  - Added: `'tauri://localhost'` and `'http://tauri.localhost'`
- **backend/.env**: Database credentials configured
- **Port**: 5000 (accessible from Tauri app)

### 4. **Package Scripts** (in `package.json`)
```json
{
  "tauri:dev": "concurrently \"npm run dev:backend\" \"tauri dev\"",
  "tauri:build": "npm run build && tauri build",
  "tauri:build:windows": "npm run build && tauri build --target x86_64-pc-windows-msvc"
}
```

---

## 🚀 Quick Start Guide

### Step 1: Install Dependencies
The Tauri CLI and API have already been installed. If you need to reinstall:
```bash
npm install -D @tauri-apps/cli @tauri-apps/api
```

### Step 2: Ensure Backend Database is Ready
Before starting development, make sure your SQL Server is running:
```bash
cd backend
node test-connection.js
```

You should see:
```
✅ CONNECTED SUCCESSFULLY TO SQL SERVER!
```

### Step 3: Start Development Mode
Run both the backend and Tauri dev environment:

#### Option A: Using npm
```bash
npm run tauri:dev
```

#### Option B: Using bun
```bash
bun run tauri:dev
```

This command will:
1. Start the backend server on `http://localhost:5000`
2. Start the Vite dev server on `http://localhost:5173`
3. Launch the Tauri development window

### Step 4: Verify Everything Works
Once the Tauri window opens:
1. Check that the dashboard loads
2. Verify that products are displayed (fetched from backend)
3. Test creating/updating/deleting products
4. Check the backend console for API requests

---

## 🏗️ Building for Production

### Build for Windows (Desktop App)
```bash
npm run tauri:build
```

Or specifically for Windows x86_64:
```bash
npm run tauri:build:windows
```

This will:
1. Build the frontend (React/Vite)
2. Build the Rust backend (Tauri)
3. Create an executable installer in `src-tauri/target/release/bundle/`

**Output:** `Stock Keeper.exe` installer and portable executable

### Build for Other Platforms
```bash
# macOS (requires macOS)
npm run build && tauri build --target universal-apple-darwin

# Linux
npm run build && tauri build --target x86_64-unknown-linux-gnu

# All supported platforms
npm run build && tauri build
```

---

## 📁 Project Structure

```
stock-keeper/
├── src/                          # React/Vite frontend
│   ├── components/              # UI components
│   ├── pages/                   # Page components
│   ├── services/                # API services
│   ├── context/                 # React context (state management)
│   ├── App.tsx                  # Main app component
│   └── main.tsx                 # Entry point
├── backend/                      # Node.js/Express backend
│   ├── routes/                  # API routes
│   ├── db.js                    # Database configuration
│   ├── index.js                 # Server entry point
│   └── .env                     # Environment variables
├── src-tauri/                    # Tauri (Rust) code
│   ├── src/                     # Rust source files
│   ├── Cargo.toml               # Rust dependencies
│   ├── tauri.conf.json          # Tauri configuration
│   ├── icons/                   # Application icons
│   └── capabilities/            # Security permissions
├── package.json                  # Frontend dependencies & scripts
└── vite.config.ts               # Vite configuration
```

---

## 🔧 Configuration Reference

### tauri.conf.json Key Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `productName` | "Stock Keeper" | App name displayed to users |
| `identifier` | "com.lewis.stockkeeper" | Unique app identifier (reverse domain) |
| `frontendDist` | "../dist" | Frontend build output directory |
| `devUrl` | "http://localhost:5173" | Vite dev server URL |
| `beforeDevCommand` | "npm run dev" | Command to run before dev mode |
| `beforeBuildCommand` | "npm run build" | Command to run before production build |
| `windows[0].title` | "Stock Keeper" | Window title |
| `windows[0].width` | 1200 | Default window width |
| `windows[0].height` | 800 | Default window height |
| `bundle.targets` | ["msi", "nsis"] | Build Windows installers |

### API Configuration

**Frontend to Backend Communication:**
- Backend URL: `http://localhost:5000/api`
- Endpoints:
  - `GET /api/products` - Get all products
  - `POST /api/products` - Create product
  - `PUT /api/products/{id}` - Update product
  - `DELETE /api/products/{id}` - Delete product
  - `GET /api/analytics/*` - Analytics endpoints
  - `GET /api/health` - Health check

**CORS Allowed Origins:**
- `http://localhost:8080` (legacy)
- `http://localhost:5173` (Vite dev)
- `http://127.0.0.1:5173` (Vite dev)
- `tauri://localhost` (Tauri app)
- `http://tauri.localhost` (Tauri app alternative)

---

## 🛠️ Development Workflow

### 1. **Start Development**
```bash
npm run tauri:dev
```

### 2. **Make Changes**
- Edit React components in `src/`
- Edit backend routes in `backend/routes/`
- Changes are hot-reloaded in the Tauri window

### 3. **Test New Features**
- Interact with the app in the dev window
- Check console for errors
- Backend logs are printed to terminal

### 4. **Rebuild When Needed**
- If Tauri config changes, restart the dev process
- If Rust code changes, rebuild with `tauri dev`
- Frontend changes are usually hot-reloaded

### 5. **Build for Production**
```bash
npm run tauri:build
```

---

## 🐛 Troubleshooting

### Issue: "Backend connection refused"
**Solution:**
1. Ensure backend is running: `cd backend && npm run dev`
2. Check if port 5000 is in use: `netstat -ano | findstr :5000` (Windows)
3. Verify database connection: `cd backend && node test-connection.js`

### Issue: "Vite dev server not found"
**Solution:**
1. Vite server should start automatically with `tauri dev`
2. Check if port 5173 is available
3. Manually start Vite: `npm run dev` in a separate terminal

### Issue: "Database connection failed"
**Solution:**
1. Verify SQL Server is running
2. Check credentials in `backend/.env`
3. Run: `cd backend && node test-connection.js`
4. See: `backend/ENV_CONFIG_GUIDE.md` for detailed troubleshooting

### Issue: "Build fails with Rust errors"
**Solution:**
1. Ensure Rust is installed: `rustc --version`
2. Update Rust: `rustup update`
3. Clear build cache: `cd src-tauri && cargo clean`
4. Rebuild: `npm run tauri:build`

### Issue: "Windows build fails with MSI errors"
**Solution:**
1. Install WiX Toolset: https://wixtoolset.org/releases/
2. Ensure Visual C++ build tools are installed
3. Retry build: `npm run tauri:build:windows`

---

## 📦 Dependencies Installed

### Frontend
- React 18.3.1
- Vite 5.4.19
- React Router v6
- TanStack React Query v5
- Tailwind CSS 3.4.17
- shadcn/ui components

### Backend
- Express 4.18.2
- mssql 9.0.1 (SQL Server driver)
- CORS 2.8.5
- dotenv 16.3.1

### Tauri
- @tauri-apps/cli 2.5.3
- @tauri-apps/api 2.x
- tauri-plugin-log 2.x

---

## 📝 Environment Variables

### Backend (.env)
```env
DB_SERVER=localhost              # SQL Server hostname
DB_NAME=stock                    # Database name
DB_USER=lewis                    # Database user
DB_PASSWORD=StrongPassword123   # Database password
DB_ENCRYPT=false                # Use encryption
DB_CONNECTION_TIMEOUT=30000     # Connection timeout (ms)
DB_REQUEST_TIMEOUT=30000        # Request timeout (ms)
PORT=5000                        # Backend server port
NODE_ENV=development             # Environment mode
```

### Frontend
Configured in `vite.config.ts`:
- `VITE_API_URL`: Backend API URL (defaults to `http://localhost:5000/api`)

---

## 🔐 Security Considerations

1. **CORS**: Only specific origins are allowed to connect to the backend
2. **Environment Variables**: Sensitive data (passwords) stored in `.env` (not committed to git)
3. **CSP**: Content Security Policy is set to `null` (review before production)
4. **Tauri Permissions**: Minimal permissions enabled by default in `capabilities/default.json`

For production:
- Review and tighten CSP settings
- Ensure database credentials are managed securely
- Use environment variable management service
- Consider API authentication tokens

---

## 🚀 Next Steps

1. **Start Development:**
   ```bash
   npm run tauri:dev
   ```

2. **Test the App:**
   - Navigate through pages
   - Create/edit/delete products
   - Check console for errors

3. **Build for Production:**
   ```bash
   npm run tauri:build
   ```

4. **Distribute:**
   - Find `.exe` installer in `src-tauri/target/release/bundle/msi/`
   - Share with users or distribute via app store

---

## 📚 Additional Resources

- **Tauri Docs**: https://tauri.app/
- **Vite Docs**: https://vitejs.dev/
- **React Docs**: https://react.dev/
- **Express Docs**: https://expressjs.com/
- **Tailwind CSS**: https://tailwindcss.com/

---

## ✅ Integration Checklist

- [x] Tauri CLI installed
- [x] Tauri project initialized
- [x] tauri.conf.json configured
- [x] Frontend Vite configured for Tauri
- [x] Backend CORS updated for Tauri
- [x] Database environment variables set
- [x] Package scripts added
- [x] Development mode tested (ready)
- [x] Production build ready
- [x] Documentation created

---

## 🎯 Success Criteria

Your Tauri integration is complete when:

✅ `npm run tauri:dev` starts without errors
✅ Frontend loads in Tauri window
✅ Products display from database
✅ CRUD operations work (Create/Read/Update/Delete)
✅ Backend console shows API requests
✅ `npm run tauri:build` produces .exe file
✅ Built .exe runs standalone on Windows

---

## 📞 Support

For issues:
1. Check console output for error messages
2. Review troubleshooting section above
3. Check individual guides:
   - `backend/ENV_CONFIG_GUIDE.md` - Database setup
   - `backend/SQL_SERVER_SETUP.md` - SQL Server configuration
   - `backend/SETUP_AND_API.md` - API documentation

---

**Integration Status:** ✅ **COMPLETE**

Your Stock Keeper app is now ready to run as a Tauri desktop application!
