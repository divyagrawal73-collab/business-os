import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { motion } from "framer-motion";
import { Activity, TrendingUp, Users, FileText } from "lucide-react";

interface CompanyData {
    name: string;
    created_at: string;
}

const stats = [
    { icon: TrendingUp, label: "Revenue", value: "₹0", change: "+0%" },
    { icon: Users, label: "Customers", value: "0", change: "+0%" },
    { icon: FileText, label: "Invoices", value: "0", change: "+0%" },
    { icon: Activity, label: "Active", value: "Connected", change: "" },
];

export default function Dashboard() {
    const [pingResponse, setPingResponse] = useState<string>("");
    const [companyData, setCompanyData] = useState<CompanyData | null>(null);
    const [loading, setLoading] = useState(false);

    useEffect(() => {
        // Test ping command on mount
        testPing();
    }, []);

    const testPing = async () => {
        try {
            const response = await invoke<string>("ping");
            setPingResponse(response);
        } catch (error) {
            console.error("Ping failed:", error);
            setPingResponse("Failed to connect to backend");
        }
    };

    const createDemoCompany = async () => {
        setLoading(true);
        try {
            const company = await invoke<CompanyData>("create_demo_company");
            setCompanyData(company);
        } catch (error) {
            console.error("Failed to create company:", error);
        } finally {
            setLoading(false);
        }
    };

    return (
        <div className="space-y-6">
            {/* Header */}
            <div>
                <h1 className="text-3xl font-bold">Dashboard</h1>
                <p className="text-muted-foreground mt-1">
                    Welcome to Business OS - Your AI-Powered Accounting Suite
                </p>
            </div>

            {/* Stats Grid */}
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
                {stats.map((stat, index) => {
                    const Icon = stat.icon;
                    return (
                        <motion.div
                            key={stat.label}
                            className="bg-card border border-border rounded-lg p-6"
                            initial={{ opacity: 0, y: 20 }}
                            animate={{ opacity: 1, y: 0 }}
                            transition={{ duration: 0.3, delay: index * 0.1 }}
                            whileHover={{ y: -4 }}
                        >
                            <div className="flex items-center justify-between">
                                <div>
                                    <p className="text-sm text-muted-foreground">{stat.label}</p>
                                    <p className="text-2xl font-bold mt-1">{stat.value}</p>
                                    {stat.change && (
                                        <p className="text-sm text-green-500 mt-1">{stat.change}</p>
                                    )}
                                </div>
                                <div className="p-3 bg-primary/10 rounded-lg">
                                    <Icon className="text-primary" size={24} />
                                </div>
                            </div>
                        </motion.div>
                    );
                })}
            </div>

            {/* Backend Connection Test */}
            <motion.div
                className="bg-card border border-border rounded-lg p-6 space-y-4"
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.3, delay: 0.4 }}
            >
                <h2 className="text-xl font-semibold">Backend Connection Test</h2>

                <div className="space-y-4">
                    <div>
                        <p className="text-sm text-muted-foreground mb-2">Ping Response:</p>
                        <div className="bg-background border border-border rounded-lg p-3">
                            <code className="text-sm">
                                {pingResponse || "Testing connection..."}
                            </code>
                        </div>
                    </div>

                    <div>
                        <button
                            onClick={createDemoCompany}
                            disabled={loading}
                            className="px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:opacity-90 transition-opacity disabled:opacity-50"
                        >
                            {loading ? "Creating..." : "Create Demo Company"}
                        </button>
                    </div>

                    {companyData && (
                        <div>
                            <p className="text-sm text-muted-foreground mb-2">Company Created:</p>
                            <div className="bg-background border border-border rounded-lg p-3">
                                <p className="text-sm">
                                    <strong>Name:</strong> {companyData.name}
                                </p>
                                <p className="text-sm mt-1">
                                    <strong>Created:</strong> {new Date(companyData.created_at).toLocaleString()}
                                </p>
                            </div>
                        </div>
                    )}
                </div>
            </motion.div>
        </div>
    );
}
