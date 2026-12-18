// structuration des variables a faire
pub fn info() {
    let hard: (u8, u32, u64, f32, f64, f32, f64, f64) = hardware_info();
    let server: (String, String, &'static str, char) = servers_info();
    let network: (&'static str, String, f32, String, String) = network_info();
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
        server.1,
        server.0,
        server.3,
        server.2,
        hard.0,
        hard.6,
        hard.1,
        hard.5,
        hard.3,
        hard.4,
        hard.7,
        network.0,
        network.1,
        network.2,
        network.3,
        hard.2,
        network.1,
        network.4
    );
}

fn hardware_info() -> (u8, u32, u64, f32, f64, f32, f64, f64) {
    let cpu_cores: u8 = 8;
    let ram_gb: f64 = 32.0;
    let disk_gb: u32 = 512;
    let uptime_days: u64 = 532;
    let cpu_usage: f32 = 72.2;
    let ram_usage: f64 = 25.75;
    let temperature: f32 = 64.8;
    let ram_gb: f64 = ram_gb as f64;
    let used_ram: f64 = ((ram_gb as f64) * ram_usage) / (100_f64) ;

    (
        cpu_cores,
        disk_gb,
        uptime_days,
        cpu_usage,
        ram_usage,
        temperature,
        ram_gb,
        used_ram,
    )
}

fn servers_info() -> (String, String, &'static str, char) {
    let server_id: String = String::from("SV-BD-1001");
    let server_name: String = String::from("Production-01");
    let environment: &str = "Production";
    let server_class: char = 'P';

    (server_id, server_name, environment, server_class)
}

fn network_info() -> (&'static str, String, f32, String, String) {
    let server_ip: &str = "192.168.1.10";
    let network_active: bool = true;
    let latency: f32 = 13.2;
    let mut status: String = String::from("OFFLINE");
    let mut firewall_status: String = String::from("NOT ACTIVE");
    let server_online: bool = true;
    let firewall_enabled: bool = true;
    let maintenance_mode: bool = true;
    let mut maint: String = String::from("No maintenance");
    if maintenance_mode {
        maint = String::from("Maintaining");
    }

    if server_online && !maintenance_mode && network_active {
        status = String::from("ONLINE");
    }

    if firewall_enabled {
        firewall_status = String::from("ACTIVE");
    }

    (server_ip, status, latency, firewall_status, maint)
}
