# Business OS - AI-Powered Local-First Accounting Desktop Application

A modern, production-grade accounting desktop application built with Tauri, React, TypeScript, and Rust.

## 🏗 Project Structure

```
business-os/
├── apps/
│   └── desktop/              # Tauri desktop application
│       ├── src/              # React frontend
│       └── src-tauri/        # Rust backend
├── packages/
│   └── ui/                   # Shared UI components
├── Cargo.toml                # Rust workspace configuration
├── pnpm-workspace.yaml       # pnpm monorepo configuration
└── .env                      # Environment variables
```

## 🚀 Tech Stack

### Frontend
- **React 18** - UI library
- **TypeScript** - Type-safe JavaScript
- **TailwindCSS** - Utility-first CSS framework
- **ShadCN UI** - High-quality component library
- **Framer Motion** - Smooth animations
- **Recharts** - Data visualization

### Backend
- **Tauri 2.0** - Desktop application framework
- **Rust** - Systems programming language
- **SQLite** - Local-first database
- **SQLx** - Type-safe SQL queries
- **Clean Architecture** - Organized code structure

## 📋 Prerequisites

All dependencies are automatically installed:

- ✅ Node.js LTS (v24.13.0)
- ✅ pnpm (v10.29.2)
- ✅ Rust (v1.93.0)
- ✅ Tauri CLI (v2.10.0)
- ✅ Visual Studio Build Tools (for Windows)

## 🛠 Installation

1. **Clone the repository**
   ```powershell
   cd "Z:\Projects\Accounting software"
   ```

2. **Install dependencies**
   ```powershell
   cd business-os
   pnpm install
   ```

3. **Set up the database**
   The database will be automatically created on first run.

## 🏃 Development

### Run the development server
```powershell
cd apps/desktop
pnpm tauri dev
```

The application will launch with hot-reload enabled for both frontend and backend.

### Build for production
```powershell
cd apps/desktop
pnpm tauri build
```

The compiled application will be in `apps/desktop/src-tauri/target/release/`.

## 🗄 Database

- **Type**: SQLite
- **Location**: `./data/business.db`
- **Migrations**: Managed by SQLx
- **Auto-created**: Yes, on first run

## 🏛 Architecture

The Rust backend follows Clean Architecture principles:

```
src-tauri/src/
├── domain/              # Business entities and value objects
│   ├── entities/
│   └── value_objects/
├── application/         # Business logic and use cases
│   └── services/
├── infrastructure/      # External concerns (DB, file system)
│   ├── database/
│   └── repositories/
└── interface/           # Tauri commands (API layer)
    └── commands/
```

## 📦 Available Commands

### Frontend Commands
```powershell
# Install dependencies
pnpm install

# Run development server
pnpm tauri dev

# Build for production
pnpm tauri build

# Run TypeScript checks
pnpm tsc --noEmit

# Format code
pnpm format
```

### Backend Commands
```powershell
# Build Rust code
cargo build

# Run Clippy (linter)
cargo clippy

# Run tests
cargo test

# Format code
cargo fmt
```

## 🌙 Features

- ✅ Dark mode enabled
- ✅ Smooth animations with Framer Motion
- ✅ Type-safe database queries with SQLx
- ✅ Clean Architecture separation
- ✅ Production-ready structure
- ✅ Local-first data storage

## 🔧 Environment Variables

Configure in `.env`:

```env
DATABASE_URL=sqlite:./data/business.db
APP_ENV=development
```

## 📝 Development Notes

- Frontend runs on Vite dev server
- Backend compiles with Rust's incremental compilation
- Database migrations run automatically on startup
- All dependencies are managed through workspace configuration

## 🧪 Testing

The application includes:
- Database connection verification on startup
- Tauri command integration tests
- Frontend-backend communication validation

## 📄 License

Proprietary - Business OS

## 🤝 Contributing

This is a production project. Follow the established architecture patterns.

---

**Built with ❤️ using Tauri, React, and Rust**
