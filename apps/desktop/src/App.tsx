import { BrowserRouter as Router, Routes, Route } from "react-router-dom";
import { motion } from "framer-motion";
import Sidebar from "./components/Sidebar";
import CommandBar from "./components/CommandBar";
import Dashboard from "./pages/Dashboard";

function App() {
    return (
        <Router>
            <div className="flex h-screen bg-background text-foreground overflow-hidden">
                {/* Sidebar */}
                <Sidebar />

                {/* Main Content Area */}
                <div className="flex-1 flex flex-col">
                    {/* Command Bar */}
                    <CommandBar />

                    {/* Page Content with Animation */}
                    <motion.main
                        className="flex-1 overflow-auto p-6"
                        initial={{ opacity: 0, y: 20 }}
                        animate={{ opacity: 1, y: 0 }}
                        transition={{ duration: 0.3 }}
                    >
                        <Routes>
                            <Route path="/" element={<Dashboard />} />
                        </Routes>
                    </motion.main>
                </div>
            </div>
        </Router>
    );
}

export default App;
