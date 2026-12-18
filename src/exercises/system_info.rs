
// structuration des variables a faire
pub fn info() {
    let cpu_cores: u8 = 8;
    let ram_gb: u32 = 32;
    let disk_gb: u32 = 512;
    let uptime_days: u64 = 532;
    let server_id: usize = 1001;
    let cpu_usage: f32 = 72.2;
    let ram_usage: f64 = 18.75;
    let temperature: f32 = 64.8;
    let server_online: bool = true;
    let firewall_enabled: bool = true;
    let server_class: char = 'P';
    let server_name: String = String::from("Production-01");
    let environment: &str = "Production";
    let server_ip: &str = "192.168.1.10";
    let server_port: u16 = 8080;
    let network_active: bool = true;
    let latency: f32 = 13.2;
    let ram_usage: u32 = ram_usage as u32;
    let used_ram: u32 = (ram_gb * ram_usage) / 100;
    let maintenance_mode: bool= true;

    let mut status: String = String::from("OFFLINE");

    if server_online{
        status = String::from("ONLINE");
    } 
    
    let mut maint : String = String::from("No maintenance");
    
    if maintenance_mode {
        maint = String::from("Maintaining");
    } 

    println!(
        "
        SYSTEM INFORMATION REPORT
        SERVER MONITORING — PRODUCTION
        
        SERVER INFORMATION
        - Name: {server_name}
        - ID: {server_id}
        - Class: {server_class}
        - Environment: {environment}
        HARDWARE
        - CPU: {cpu_cores} cores
        - RAM: {ram_gb} GB
        - Disk: {disk_gb} GB
        - Temperature: {temperature} °C
        PERFORMANCE
        - CPU usage: {cpu_usage} %
        - RAM usage: {ram_usage} %
        - Used RAM: {used_ram} GB
        NETWORK
        - IP: {server_ip}
        - Port: {server_port}
        - Network: {network_active}
        - Average latency: {latency} ms
        - fireeall status: {firewall_enabled}
        STATUS
        - Uptimes: {uptime_days}
        - Status: {status}
        - Maintenance: {maint}
        End of report
        "
    );
}
