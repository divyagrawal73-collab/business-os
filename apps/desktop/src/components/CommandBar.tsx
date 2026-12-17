import { motion } from "framer-motion";
import { Search, Bell, User } from "lucide-react";

export default function CommandBar() {
    return (
        <motion.header
            className="h-16 bg-card border-b border-border flex items-center justify-between px-6"
            initial={{ y: -50, opacity: 0 }}
            animate={{ y: 0, opacity: 1 }}
            transition={{ duration: 0.3 }}
        >
            {/* Search Bar */}
            <div className="flex-1 max-w-xl">
                <div className="relative">
                    <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 text-muted-foreground" size={18} />
                    <input
                        type="text"
                        placeholder="Search commands (Ctrl+K)"
                        className="w-full bg-background border border-border rounded-lg pl-10 pr-4 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-ring"
                    />
                </div>
            </div>

            {/* Action Icons */}
            <div className="flex items-center gap-4">
                <motion.button
                    className="p-2 rounded-lg hover:bg-accent transition-colors relative"
                    whileHover={{ scale: 1.05 }}
                    whileTap={{ scale: 0.95 }}
                >
                    <Bell size={20} className="text-muted-foreground" />
                    <span className="absolute top-1 right-1 w-2 h-2 bg-destructive rounded-full"></span>
                </motion.button>

                <motion.button
                    className="flex items-center gap-2 p-2 rounded-lg hover:bg-accent transition-colors"
                    whileHover={{ scale: 1.05 }}
                    whileTap={{ scale: 0.95 }}
                >
                    <div className="w-8 h-8 bg-primary rounded-full flex items-center justify-center">
                        <User size={18} className="text-primary-foreground" />
                    </div>
                </motion.button>
            </div>
        </motion.header>
    );
}
