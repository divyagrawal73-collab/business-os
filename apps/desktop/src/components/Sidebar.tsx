import { motion } from "framer-motion";
import { Home, FileText, Settings, Users, DollarSign } from "lucide-react";
import { Link, useLocation } from "react-router-dom";

const navItems = [
    { path: "/", icon: Home, label: "Dashboard" },
    { path: "/invoices", icon: FileText, label: "Invoices" },
    { path: "/customers", icon: Users, label: "Customers" },
    { path: "/accounting", icon: DollarSign, label: "Accounting" },
    { path: "/settings", icon: Settings, label: "Settings" },
];

export default function Sidebar() {
    const location = useLocation();

    return (
        <motion.aside
            className="w-64 bg-card border-r border-border flex flex-col"
            initial={{ x: -100, opacity: 0 }}
            animate={{ x: 0, opacity: 1 }}
            transition={{ duration: 0.3 }}
        >
            {/* Logo */}
            <div className="p-6 border-b border-border">
                <h1 className="text-2xl font-bold bg-gradient-to-r from-primary to-blue-400 bg-clip-text text-transparent">
                    Business OS
                </h1>
                <p className="text-sm text-muted-foreground mt-1">Accounting Suite</p>
            </div>

            {/* Navigation */}
            <nav className="flex-1 p-4">
                <ul className="space-y-2">
                    {navItems.map((item) => {
                        const Icon = item.icon;
                        const isActive = location.pathname === item.path;

                        return (
                            <li key={item.path}>
                                <Link to={item.path}>
                                    <motion.div
                                        className={`flex items-center gap-3 px-4 py-3 rounded-lg transition-colors ${isActive
                                                ? "bg-primary text-primary-foreground"
                                                : "text-muted-foreground hover:bg-accent hover:text-accent-foreground"
                                            }`}
                                        whileHover={{ x: 4 }}
                                        whileTap={{ scale: 0.98 }}
                                    >
                                        <Icon size={20} />
                                        <span className="font-medium">{item.label}</span>
                                    </motion.div>
                                </Link>
                            </li>
                        );
                    })}
                </ul>
            </nav>

            {/* Footer */}
            <div className="p-4 border-t border-border">
                <p className="text-xs text-muted-foreground text-center">
                    Version 0.1.0 • Built with Tauri
                </p>
            </div>
        </motion.aside>
    );
}
