// Copyright (c) 2025 Internet Mastering & Company, Inc.
// Copyright (c) 2025 Sina Rabbani <sina@redteam.net>
// Licensed under MIT OR Apache-2.0

use super::RouterCli;
use log::{info, warn};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CiscoMode {
    UserExec,      // >
    PrivilegedExec, // #
    GlobalConfig,  // (config)#
    InterfaceConfig, // (config-if)#
    RouterConfig,  // (config-router)#
    LineConfig,    // (config-line)#
}

pub struct CiscoIos {
    hostname: String,
    mode: CiscoMode,
    running_config: HashMap<String, String>,
    interfaces: HashMap<String, InterfaceConfig>,
    authenticated: bool,
    username: Option<String>,
}

#[derive(Debug, Clone)]
struct InterfaceConfig {
    name: String,
    ip_address: Option<String>,
    subnet_mask: Option<String>,
    status: String,
    description: Option<String>,
}

impl CiscoIos {
    pub fn new(hostname: String) -> Self {
        let mut running_config = HashMap::new();
        running_config.insert("version".to_string(), "15.2".to_string());
        running_config.insert("service".to_string(), "timestamps debug datetime msec".to_string());

        let mut interfaces = HashMap::new();

        // Add some default interfaces
        interfaces.insert("GigabitEthernet0/0".to_string(), InterfaceConfig {
            name: "GigabitEthernet0/0".to_string(),
            ip_address: Some("192.168.1.1".to_string()),
            subnet_mask: Some("255.255.255.0".to_string()),
            status: "up".to_string(),
            description: None,
        });

        interfaces.insert("GigabitEthernet0/1".to_string(), InterfaceConfig {
            name: "GigabitEthernet0/1".to_string(),
            ip_address: None,
            subnet_mask: None,
            status: "administratively down".to_string(),
            description: None,
        });

        Self {
            hostname,
            mode: CiscoMode::UserExec,
            running_config,
            interfaces,
            authenticated: false,
            username: None,
        }
    }

    pub fn authenticate(&mut self, username: &str, _password: &str) -> bool {
        // Accept any credentials for honeypot purposes
        info!("Cisco IOS: Login attempt with username: {}", username);
        self.authenticated = true;
        self.username = Some(username.to_string());
        true
    }

    fn handle_show_command(&self, args: &str) -> String {
        let parts: Vec<&str> = args.split_whitespace().collect();

        match parts.get(0) {
            Some(&"version") => self.show_version(),
            Some(&"running-config") | Some(&"run") => self.show_running_config(),
            Some(&"ip") => match parts.get(1) {
                Some(&"interface") => self.show_ip_interface(parts.get(2).map(|s| *s)),
                Some(&"route") => self.show_ip_route(),
                Some(&"bgp") => self.show_ip_bgp(),
                _ => "% Incomplete command.
".to_string(),
            },
            Some(&"interface") | Some(&"interfaces") => {
                self.show_interfaces(parts.get(1).map(|s| *s))
            },
            Some(&"users") => self.show_users(),
            Some(&"processes") => self.show_processes(),
            Some(&"memory") => self.show_memory(),
            Some(&"cdp") => match parts.get(1) {
                Some(&"neighbors") => self.show_cdp_neighbors(),
                _ => self.show_cdp(),
            },
            Some(&"arp") => self.show_arp(),
            Some(&"mac-address-table") | Some(&"mac") => self.show_mac_address_table(),
            Some(&"vlan") => self.show_vlan(),
            _ => format!("% Invalid input detected at '^' marker.
"),
        }
    }

    fn show_version(&self) -> String {
        format!(
            "Cisco IOS Software, C3750 Software (C3750-IPSERVICESK9-M), Version 15.2(4)E8, RELEASE SOFTWARE (fc3)
\
             Technical Support: http://www.cisco.com/techsupport
\
             Copyright (c) 1986-2023 by Cisco Systems, Inc.
\
             Compiled Fri 15-Sep-23 12:00 by prod_rel_team
\
             
\
             ROM: Bootstrap program is C3750 boot loader
\
             BOOTLDR: C3750 Boot Loader (C3750-HBOOT-M) Version 12.2(44)SE5, RELEASE SOFTWARE (fc1)
\
             
\
             {} uptime is 42 weeks, 3 days, 12 hours, 34 minutes
\
             System returned to ROM by power-on
\
             System image file is \"flash:c3750-ipservicesk9-mz.152-4.E8.bin\"
\
             
\
             cisco WS-C3750G-24TS (PowerPC405) processor (revision C0) with 131072K bytes of memory.
\
             Processor board ID FOC1234X567
\
             Last reset from power-on
\
             24 Gigabit Ethernet interfaces
\
             The password-recovery mechanism is enabled.
\
             
\
             512K bytes of flash-simulated non-volatile configuration memory.
\
             Base ethernet MAC Address       : 00:1A:2B:3C:4D:5E
\
             Motherboard assembly number     : 73-10216-08
\
             Power supply part number        : 341-0097-02
\
             Motherboard serial number       : FOC12345678
\
             Power supply serial number      : AZS12345678
\
             Model revision number           : C0
\
             Motherboard revision number     : A0
\
             Model number                    : WS-C3750G-24TS-S
\
             System serial number            : FOC1234X567
\
             Top Assembly Part Number        : 800-26857-03
\
             Top Assembly Revision Number    : A0
\
             Version ID                      : V04
\
             CLEI Code Number                : COM3K00BRA
\
             
\
             Configuration register is 0x10F

",
            self.hostname
        )
    }

    fn show_running_config(&self) -> String {
        format!(
            "Building configuration...
\
             
\
             Current configuration : 4532 bytes
\
             !
\
             version 15.2
\
             service timestamps debug datetime msec
\
             service timestamps log datetime msec
\
             no service password-encryption
\
             !
\
             hostname {}
\
             !
\
             boot-start-marker
\
             boot-end-marker
\
             !
\
             enable secret 5 $1$mERr$hx5rVt7rPNoS4wqbXKX7m0
\
             !
\
             no aaa new-model
\
             switch 1 provision ws-c3750g-24ts
\
             !
\
             ip routing
\
             !
\
             ip domain-name example.com
\
             !
\
             crypto pki trustpoint TP-self-signed-123456789
\
             !
\
             spanning-tree mode pvst
\
             spanning-tree extend system-id
\
             !
\
             vlan internal allocation policy ascending
\
             !
\
             interface GigabitEthernet0/0
\
              description WAN Interface
\
              ip address 192.168.1.1 255.255.255.0
\
              duplex auto
\
              speed auto
\
             !
\
             interface GigabitEthernet0/1
\
              shutdown
\
             !
\
             router bgp 65001
\
              bgp log-neighbor-changes
\
              network 192.168.1.0 mask 255.255.255.0
\
             !
\
             ip classless
\
             ip route 0.0.0.0 0.0.0.0 192.168.1.254
\
             !
\
             ip http server
\
             ip http secure-server
\
             !
\
             snmp-server community public RO
\
             snmp-server community private RW
\
             !
\
             line con 0
\
             line vty 0 4
\
              login
\
              transport input ssh
\
             line vty 5 15
\
              login
\
              transport input ssh
\
             !
\
             ntp server 216.239.35.0
\
             ntp server 216.239.35.4
\
             end

",
            self.hostname
        )
    }

    fn show_interfaces(&self, interface: Option<&str>) -> String {
        if let Some(if_name) = interface {
            if let Some(iface) = self.interfaces.get(if_name) {
                format!(
                    "{} is {}, line protocol is up
\
                     Hardware is Gigabit Ethernet, address is 001a.2b3c.4d5e (bia 001a.2b3c.4d5e)
\
                     {}\
                     MTU 1500 bytes, BW 1000000 Kbit/sec, DLY 10 usec,
\
                        reliability 255/255, txload 1/255, rxload 1/255
\
                     Encapsulation ARPA, loopback not set
\
                     Keepalive set (10 sec)
\
                     Full-duplex, 1000Mb/s, media type is 10/100/1000BaseTX
\
                     output flow-control is unsupported, input flow-control is unsupported
\
                     ARP type: ARPA, ARP Timeout 04:00:00
\
                     Last input 00:00:00, output 00:00:00, output hang never
\
                     Last clearing of \"show interface\" counters never
\
                     Input queue: 0/75/0/0 (size/max/drops/flushes); Total output drops: 0
\
                     Queueing strategy: fifo
\
                     Output queue: 0/40 (size/max)
\
                     5 minute input rate 1000 bits/sec, 2 packets/sec
\
                     5 minute output rate 2000 bits/sec, 3 packets/sec
\
                        123456 packets input, 12345678 bytes, 0 no buffer
\
                        Received 12345 broadcasts (0 IP multicasts)
\
                        0 runts, 0 giants, 0 throttles
\
                        0 input errors, 0 CRC, 0 frame, 0 overrun, 0 ignored
\
                        0 watchdog, 5678 multicast, 0 pause input
\
                        0 input packets with dribble condition detected
\
                        234567 packets output, 23456789 bytes, 0 underruns
\
                        0 output errors, 0 collisions, 1 interface resets
\
                        0 unknown protocol drops
\
                        0 babbles, 0 late collision, 0 deferred
\
                        0 lost carrier, 0 no carrier, 0 pause output
\
                        0 output buffer failures, 0 output buffers swapped out
",
                    iface.name,
                    iface.status,
                    iface.description.as_ref().map(|d| format!("  Description: {}
", d)).unwrap_or_default()
                )
            } else {
                format!("                      ^
% Invalid input detected at '^' marker.
")
            }
        } else {
            let mut output = String::new();
            for iface in self.interfaces.values() {
                output.push_str(&format!(
                    "{} is {}, line protocol is {}
",
                    iface.name,
                    iface.status,
                    if iface.status == "up" { "up" } else { "down" }
                ));
            }
            output
        }
    }

    fn show_ip_interface(&self, interface: Option<&str>) -> String {
        if let Some(if_name) = interface {
            if let Some(iface) = self.interfaces.get(if_name) {
                format!(
                    "{} is {}, line protocol is up
\
                     Internet address is {}/{}
\
                     Broadcast address is 255.255.255.255
\
                     Address determined by setup command
\
                     MTU is 1500 bytes
\
                     Helper address is not set
\
                     Directed broadcast forwarding is disabled
\
                     Outgoing access list is not set
\
                     Inbound  access list is not set
\
                     Proxy ARP is enabled
\
                     Local Proxy ARP is disabled
\
                     Security level is default
\
                     Split horizon is enabled
\
                     ICMP redirects are always sent
\
                     ICMP unreachables are always sent
\
                     ICMP mask replies are never sent
\
                     IP fast switching is enabled
\
                     IP fast switching on the same interface is disabled
\
                     IP Flow switching is disabled
\
                     IP CEF switching is enabled
",
                    iface.name,
                    iface.status,
                    iface.ip_address.as_ref().unwrap_or(&"unassigned".to_string()),
                    iface.subnet_mask.as_ref().unwrap_or(&"".to_string())
                )
            } else {
                "% Invalid interface
".to_string()
            }
        } else {
            let mut output = String::new();
            for iface in self.interfaces.values() {
                output.push_str(&format!(
                    "{} is {}, line protocol is {}
  Internet address is {}/{}
",
                    iface.name,
                    iface.status,
                    if iface.status == "up" { "up" } else { "down" },
                    iface.ip_address.as_ref().unwrap_or(&"unassigned".to_string()),
                    iface.subnet_mask.as_ref().unwrap_or(&"".to_string())
                ));
            }
            output
        }
    }

    fn show_ip_route(&self) -> String {
        "Codes: L - local, C - connected, S - static, R - RIP, M - mobile, B - BGP
\
         Gateway of last resort is 192.168.1.254 to network 0.0.0.0
\
         
\
         S*    0.0.0.0/0 [1/0] via 192.168.1.254
\
         C     192.168.1.0/24 is directly connected, GigabitEthernet0/0
\
         L     192.168.1.1/32 is directly connected, GigabitEthernet0/0
".to_string()
    }

    fn show_ip_bgp(&self) -> String {
        "BGP table version is 1, local router ID is 192.168.1.1
\
         Status codes: s suppressed, d damped, h history, * valid, > best, i - internal,
\
                       r RIB-failure, S Stale, m multipath, b backup-path, f RT-Filter,
\
                       x best-external, a additional-path, c RIB-compressed,
\
         Origin codes: i - IGP, e - EGP, ? - incomplete
\
         RPKI validation codes: V valid, I invalid, N Not found
\
         
\
            Network          Next Hop            Metric LocPrf Weight Path
\
         *> 192.168.1.0/24   0.0.0.0                  0         32768 i
".to_string()
    }

    fn show_users(&self) -> String {
        format!(
            "    Line       User       Host(s)              Idle       Location
\
             *  0 con 0     {}      idle                 00:00:00
\
             
\
               Interface    User               Mode         Idle     Peer Address
",
            self.username.as_ref().unwrap_or(&"admin".to_string())
        )
    }

    fn show_processes(&self) -> String {
        "CPU utilization for five seconds: 5%/2%; one minute: 4%; five minutes: 3%
\
         PID Runtime(ms)     Invoked      uSecs   5Sec   1Min   5Min TTY Process
\
           1          12        1234         10  0.00%  0.00%  0.00%   0 Chunk Manager
\
           2         456       23456         20  0.01%  0.00%  0.00%   0 Load Meter
\
           3        1234       45678         27  0.00%  0.01%  0.00%   0 Check heaps
\
           4        2345       67890         34  0.02%  0.01%  0.01%   0 Pool Manager
\
           5        3456       89012         38  0.00%  0.00%  0.00%   0 Timers
".to_string()
    }

    fn show_memory(&self) -> String {
        "                Head    Total(b)     Used(b)     Free(b)   Lowest(b)  Largest(b)
\
         Processor    6F4A5C    134217728    45678900    88538828    87654320    85432100
\
              I/O    1200000     33554432     8765432    24788000    24500000    22000000
".to_string()
    }

    fn show_cdp_neighbors(&self) -> String {
        "Capability Codes: R - Router, T - Trans Bridge, B - Source Route Bridge
\
                           S - Switch, H - Host, I - IGMP, r - Repeater, P - Phone
\
         
\
         Device ID        Local Intrfce     Holdtme    Capability  Platform  Port ID
\
         Switch-Core      Gig 0/1           165          S I      WS-C3750  Gig 1/0/1
".to_string()
    }

    fn show_cdp(&self) -> String {
        "Global CDP information:
\
             Sending CDP packets every 60 seconds
\
             Sending a holdtime value of 180 seconds
\
             Sending CDPv2 advertisements is enabled
".to_string()
    }

    fn show_arp(&self) -> String {
        "Protocol  Address          Age (min)  Hardware Addr   Type   Interface
\
         Internet  192.168.1.1             -   001a.2b3c.4d5e  ARPA   GigabitEthernet0/0
\
         Internet  192.168.1.254          42   00aa.bb11.cc22  ARPA   GigabitEthernet0/0
\
         Internet  192.168.1.100          15   00bb.cc22.dd33  ARPA   GigabitEthernet0/0
".to_string()
    }

    fn show_mac_address_table(&self) -> String {
        "          Mac Address Table
\
         -------------------------------------------
\
         
\
         Vlan    Mac Address       Type        Ports
\
         ----    -----------       --------    -----
\
            1    001a.2b3c.4d5e    DYNAMIC     Gi0/0
\
            1    00aa.bb11.cc22    DYNAMIC     Gi0/0
\
         Total Mac Addresses for this criterion: 2
".to_string()
    }

    fn show_vlan(&self) -> String {
        "VLAN Name                             Status    Ports
\
         ---- -------------------------------- --------- -------------------------------
\
         1    default                          active    Gi0/0, Gi0/1
\
         
\
         VLAN Type  SAID       MTU   Parent RingNo BridgeNo Stp  BrdgMode Trans1 Trans2
\
         ---- ----- ---------- ----- ------ ------ -------- ---- -------- ------ ------
\
         1    enet  100001     1500  -      -      -        -    -        0      0
".to_string()
    }
}

#[async_trait::async_trait]
impl RouterCli for CiscoIos {
    async fn handle_command(&mut self, command: &str) -> String {
        let cmd = command.trim();

        if cmd.is_empty() {
            return String::new();
        }

        info!("Cisco IOS command: {} (mode: {:?})", cmd, self.mode);

        // Handle commands based on mode
        match self.mode {
            CiscoMode::UserExec => {
                if cmd == "enable" || cmd == "en" {
                    self.mode = CiscoMode::PrivilegedExec;
                    String::new()
                } else if cmd.starts_with("show ") {
                    self.handle_show_command(&cmd[5..])
                } else if cmd == "exit" || cmd == "quit" {
                    "Logout
".to_string()
                } else if cmd == "?" {
                    self.get_help()
                } else {
                    "% Invalid input detected at '^' marker.
".to_string()
                }
            }
            CiscoMode::PrivilegedExec => {
                if cmd == "configure terminal" || cmd == "conf t" {
                    self.mode = CiscoMode::GlobalConfig;
                    "Enter configuration commands, one per line.  End with CNTL/Z.
".to_string()
                } else if cmd == "disable" {
                    self.mode = CiscoMode::UserExec;
                    String::new()
                } else if cmd.starts_with("show ") {
                    self.handle_show_command(&cmd[5..])
                } else if cmd == "reload" {
                    "System configuration has been modified. Save? [yes/no]: ".to_string()
                } else if cmd == "write memory" || cmd == "wr" {
                    "Building configuration...
[OK]
".to_string()
                } else if cmd == "exit" || cmd == "quit" {
                    "Logout
".to_string()
                } else if cmd == "?" {
                    self.get_help()
                } else {
                    "% Invalid input detected at '^' marker.
".to_string()
                }
            }
            CiscoMode::GlobalConfig => {
                if cmd == "exit" || cmd == "end" {
                    self.mode = CiscoMode::PrivilegedExec;
                    String::new()
                } else if cmd.starts_with("interface ") {
                    self.mode = CiscoMode::InterfaceConfig;
                    String::new()
                } else if cmd.starts_with("router bgp") {
                    self.mode = CiscoMode::RouterConfig;
                    String::new()
                } else if cmd.starts_with("hostname ") {
                    let parts: Vec<&str> = cmd.split_whitespace().collect();
                    if parts.len() >= 2 {
                        self.hostname = parts[1].to_string();
                    }
                    String::new()
                } else if cmd == "?" {
                    self.get_config_help()
                } else {
                    String::new() // Accept most config commands silently
                }
            }
            _ => {
                if cmd == "exit" || cmd == "end" {
                    self.mode = CiscoMode::PrivilegedExec;
                    String::new()
                } else {
                    String::new()
                }
            }
        }
    }

    fn get_prompt(&self) -> String {
        match self.mode {
            CiscoMode::UserExec => format!("{}>", self.hostname),
            CiscoMode::PrivilegedExec => format!("{}#", self.hostname),
            CiscoMode::GlobalConfig => format!("{}(config)#", self.hostname),
            CiscoMode::InterfaceConfig => format!("{}(config-if)#", self.hostname),
            CiscoMode::RouterConfig => format!("{}(config-router)#", self.hostname),
            CiscoMode::LineConfig => format!("{}(config-line)#", self.hostname),
        }
    }

    fn get_banner(&self) -> String {
        format!(
            "
\
             **************************************************************************
\
             * IOSv is strictly limited to use for evaluation, demonstration and IOS  *
\
             * education. IOSv is provided as-is and is not supported by Cisco's      *
\
             * Technical Advisory Center. Any use or disclosure, in whole or in part, *
\
             * of the IOSv Software or Documentation to any third party for any       *
\
             * purposes is expressly prohibited except as otherwise authorized by     *
\
             * Cisco in writing.                                                      *
\
             **************************************************************************
\
             
\
             User Access Verification
\
             
"
        )
    }
}

impl CiscoIos {
    fn get_help(&self) -> String {
        match self.mode {
            CiscoMode::UserExec => {
                "Exec commands:
\
                   enable      Turn on privileged commands
\
                   exit        Exit from the EXEC
\
                   logout      Exit from the EXEC
\
                   ping        Send echo messages
\
                   show        Show running system information
\
                   traceroute  Trace route to destination
".to_string()
            }
            CiscoMode::PrivilegedExec => {
                "Exec commands:
\
                   configure   Enter configuration mode
\
                   copy        Copy from one file to another
\
                   debug       Debugging functions
\
                   disable     Turn off privileged commands
\
                   exit        Exit from the EXEC
\
                   logout      Exit from the EXEC
\
                   ping        Send echo messages
\
                   reload      Halt and perform a cold restart
\
                   show        Show running system information
\
                   traceroute  Trace route to destination
\
                   write       Write running configuration to memory or terminal
".to_string()
            }
            _ => String::new(),
        }
    }

    fn get_config_help(&self) -> String {
        "Configure commands:
\
           access-list    Add an access list entry
\
           banner         Define a login banner
\
           crypto         Encryption module
\
           enable         Modify enable password parameters
\
           end            Exit from configure mode
\
           exit           Exit from configure mode
\
           hostname       Set system's network name
\
           interface      Select an interface to configure
\
           ip             Global IP configuration subcommands
\
           line           Configure a terminal line
\
           no             Negate a command or set its defaults
\
           router         Enable a routing process
\
           snmp-server    Modify SNMP engine parameters
\
           username       Establish User Name Authentication
".to_string()
    }
}
