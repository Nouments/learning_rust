// structuration finale V3.0

struct Hardware {
    cpu_cores: u8,
    ram_gb: f64,
    disk_gb: u32,
    cpu_usage: f32,
    ram_usage: f64,
    temperature: f32,
    used_ram: f64,
}

struct Server {
    server_id: String,
    server_name: String,
    environment: &'static str,
    server_class: char,
    uptime_days: u64,
}

struct Network {
    server_ip: &'static str,
    status: String,
    latency: f32,
    firewall_status: String,
    maint: String,
}

pub fn info() {
    let hard: Hardware = hardware_info();
    let server: Server = servers_info();
    let network: Network = network_info();
    println!(
        "
        SYSTEM INFORMATION REPORT
        SERVER MONITORING — PRODUCTION
        
        SERVER INFORMATION
        - Name: {}
        - ID: {}
        - Class: {}
        - Environment: {}
        HARDWARE
        - CPU: {} cores
        - RAM: {} GB
        - Disk: {} GB
        - Temperature: {} °C
        PERFORMANCE
        - CPU usage: {} %
        - RAM usage: {} %
        - Used RAM: {} GB
        NETWORK
        - IP: {}
        - Network: {}
        - Average latency: {} ms
        - firewall status: {}
        STATUS
        - Uptimes: {}
        - Status: {}
        - Maintenance: {}
        End of report
        ",
        server.server_name,
        server.server_id,
        server.server_class,
        server.environment,
        hard.cpu_cores,
        hard.ram_gb,
        hard.disk_gb,
        hard.temperature,
        hard.cpu_usage,
        hard.ram_usage,
        hard.used_ram,
        network.server_ip,
        network.status,
        network.latency,
        network.firewall_status,
        server.uptime_days,
        network.status,
        network.maint
    );
}

fn hardware_info() -> Hardware {
    let mut hard = Hardware {
        cpu_cores: 8,
        ram_gb: 32.0,
        disk_gb: 512,
        cpu_usage: 72.2,
        ram_usage: 25.75,
        temperature: 64.8,
        used_ram: 0.0,
    };
    let used_ram: f64 = (hard.ram_gb * hard.ram_usage) / (100_f64);
    hard.used_ram = used_ram;
    hard
}

fn servers_info() -> Server {
    Server {
        server_id: String::from("SV-BD-1001"),
        server_name: String::from("Production-01"),
        environment: "Production",
        uptime_days: 532,
        server_class: 'P',
    }
}

fn network_info() -> Network {
    let mut nt = Network {
        server_ip: "192.168.1.10",
        latency: 13.2,
        status: String::from("OFFLINE"),
        firewall_status: String::from("NOT ACTIVE"),
        maint: String::from("No maintanance"),
    };

    let network_active: bool = true;
    let server_online: bool = false;
    let firewall_enabled: bool = true;
    let maintenance_mode: bool = true;

    if maintenance_mode {
        nt.maint = String::from("Maintaining");
    }

    if server_online && !maintenance_mode && network_active {
        nt.status = String::from("ONLINE");
    }

    if firewall_enabled {
        nt.firewall_status = String::from("ACTIVE");
    }

    nt
}
