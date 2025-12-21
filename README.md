# Claudia

Claudia is a modern, AI-powered development environment designed to streamline app creation. It features a beautiful, "Lovable" style interface and a robust Rust-based backend.

## 🌟 Key Features

### 🎨 Modern UI (Frontend)
Built with **SvelteKit**, **TailwindCSS**, and **Lucide Icons**.
- **Dashboard**: A clean, dark-themed interface focused on "creating".
- **Natural Language Prompt**: Start projects by describing what you want.
- **Responsive Design**: Optimized for both desktop and mobile experiences.

![Dashboard](docs/images/dashboard.png)

### 🛠️ Modular Backend (Rust)
A scalable Actix-web backend architecture:
- **Modular Structure**: Seperated into `routes`, `models`, `actors`, and `storage`.
- **WebSocket Support**: Real-time communication for AI agents.
- **Git Integration**: Import projects directly from Git repositories.

## 📱 Workspace

The project workspace offers a specialized environment for building:

### Desktop Experience
A split-pane layout for maximum productivity:
- **Left Pane:** Chat & Terminal interactions.
- **Right Pane:** Live Preview & Code browsing.

![Workspace Desktop](docs/images/workspace_desktop.png)

### Mobile Experience
A tactile, gesture-driven interface:
- **Swipe Layout**: Swipe between Chat, Terminal, and Preview.
- **Optimized Controls**: Designed for touch interaction.

![Workspace Mobile](docs/images/workspace_mobile.png)

## 🚀 Getting Started

### Prerequisites
- Node.js & npm
- Rust & Cargo
- Git

### Installation

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/nickverneck/claudia.git
    cd claudia
    ```

2.  **Start the Backend:**
    ```bash
    cd backend
    cargo run
    ```
    The backend will start on `http://localhost:3201`.

3.  **Start the Frontend:**
    ```bash
    cd frontend
    npm install
    npm run dev
    ```
    The frontend will start on `http://localhost:3200`.

## 🏗️ Project Structure

```
claudia/
├── backend/          # Rust Actix-web backend
│   ├── src/
│   │   ├── actors/   # WebSocket actors
│   │   ├── models/   # Domain models & state
│   │   ├── routes/   # HTTP route handlers
│   │   └── storage/  # File-based persistence
│   └── ...
├── frontend/         # SvelteKit frontend
│   ├── src/
│   │   ├── lib/
│   │   │   ├── components/
│   │   │   │   ├── dashboard/
│   │   │   │   ├── mobile/
│   │   │   │   └── workspace/
│   │   └── routes/
│   └── ...
└── docs/             # Documentation & assets
```

## 🤝 Contributing
Contributions are welcome! Please feel free to submit a Pull Request.
