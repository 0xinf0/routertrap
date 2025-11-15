// Copyright (c) 2025 Internet Mastering & Company, Inc.
// Copyright (c) 2025 Sina Rabbani <sina@redteam.net>
// Licensed under MIT OR Apache-2.0

use super::RouterCli;
use log::info;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JunosMode {
    Operational,    // >
    Configuration,  // #
}

pub struct JuniperJunos {
    hostname: String,
    mode: JunosMode,
    config_path: Vec<String>,
    running_config: HashMap<String, String>,
    authenticated: bool,
    username: Option<String>,
}

impl JuniperJunos {
    pub fn new(hostname: String) -> Self {
        let mut running_config = HashMap::new();
        running_config.insert("version".to_string(), "20.4R3.8".to_string());

        Self {
            hostname,
            mode: JunosMode::Operational,
            config_path: Vec::new(),
            running_config,
            authenticated: false,
            username: None,
        }
    }

    pub fn authenticate(&mut self, username: &str, _password: &str) -> bool {
        info!("JunOS: Login attempt with username: {}", username);
        self.authenticated = true;
        self.username = Some(username.to_string());
        true
    }

    fn handle_show_command(&self, args: &str) -> String {
        let parts: Vec<&str> = args.split_whitespace().collect();

        match parts.get(0) {
            Some(&"version") => self.show_version(),
            Some(&"configuration") => self.show_configuration(),
            Some(&"interfaces") => self.show_interfaces(parts.get(1).map(|s| *s)),
            Some(&"route") => self.show_route(parts.get(1).map(|s| *s)),
            Some(&"bgp") => self.show_bgp(parts.get(1).map(|s| *s)),
            Some(&"chassis") => self.show_chassis(parts.get(1).map(|s| *s)),
            Some(&"system") => self.show_system(parts.get(1).map(|s| *s)),
            Some(&"arp") => self.show_arp(),
            Some(&"ethernet-switching") => self.show_ethernet_switching(),
            Some(&"log") => self.show_log(parts.get(1).map(|s| *s)),
            Some(&"security") => self.show_security(parts.get(1).map(|s| *s)),
            _ => format!("                     ^
syntax error.
"),
        }
    }

    fn show_version(&self) -> String {
        format!(
            "Hostname: {}
\
             Model: srx300
\
             Junos: 20.4R3.8
\
             JUNOS Software Release [20.4R3.8]
\
             
\
             {} re0:
\
             --------------------------------------------------------------------------
\
             Hostname: {}
\
             Model: srx300
\
             Junos: 20.4R3.8
\
             JUNOS Base OS boot [20.4R3.8]
\
             JUNOS Base OS Software Suite [20.4R3.8]
\
             JUNOS Online Documentation [20.4R3.8]
\
             JUNOS Crypto Software Suite [20.4R3.8]
\
             JUNOS Packet Forwarding Engine Support (SRX300) [20.4R3.8]
\
             JUNOS Services Application Level Gateways [20.4R3.8]
\
             JUNOS Services Captive Portal and Content Delivery [20.4R3.8]
\
             JUNOS Services ControlPlane Junos Network Application Platform Package [20.4R3.8]
\
             JUNOS Services AACL Container package [20.4R3.8]
\
             JUNOS Services Jflow [20.4R3.8]
\
             JUNOS Services NAT [20.4R3.8]
\
             JUNOS Services RPM [20.4R3.8]
\
             JUNOS Services RTCOM [20.4R3.8]
\
             JUNOS Routing Software Suite [20.4R3.8]

",
            self.hostname,
            self.hostname,
            self.hostname
        )
    }

    fn show_configuration(&self) -> String {
        format!(
            "## Last commit: 2024-01-15 10:30:00 UTC by {}
\
             version 20.4R3.8;
\
             system {{
\
                 host-name {};
\
                 time-zone America/New_York;
\
                 root-authentication {{
\
                     encrypted-password \"$1$mERr$hx5rVt7rPNoS4wqbXKX7m0\";
\
                 }}
\
                 name-server {{
\
                     8.8.8.8;
\
                     8.8.4.4;
\
                 }}
\
                 services {{
\
                     ssh {{
\
                         root-login allow;
\
                     }}
\
                     telnet;
\
                     netconf {{
\
                         ssh;
\
                     }}
\
                     web-management {{
\
                         http {{
\
                             interface ge-0/0/0.0;
\
                         }}
\
                         https {{
\
                             system-generated-certificate;
\
                             interface ge-0/0/0.0;
\
                         }}
\
                     }}
\
                 }}
\
                 syslog {{
\
                     user * {{
\
                         any emergency;
\
                     }}
\
                     file messages {{
\
                         any notice;
\
                         authorization info;
\
                     }}
\
                     file interactive-commands {{
\
                         interactive-commands any;
\
                     }}
\
                 }}
\
             }}
\
             security {{
\
                 screen {{
\
                     ids-option untrust-screen {{
\
                         icmp {{
\
                             ping-death;
\
                         }}
\
                         ip {{
\
                             source-route-option;
\
                             tear-drop;
\
                         }}
\
                         tcp {{
\
                             syn-flood {{
\
                                 alarm-threshold 1024;
\
                                 attack-threshold 200;
\
                                 source-threshold 1024;
\
                                 destination-threshold 2048;
\
                                 timeout 20;
\
                             }}
\
                             land;
\
                         }}
\
                     }}
\
                 }}
\
                 zones {{
\
                     security-zone trust {{
\
                         host-inbound-traffic {{
\
                             system-services {{
\
                                 all;
\
                             }}
\
                             protocols {{
\
                                 all;
\
                             }}
\
                         }}
\
                         interfaces {{
\
                             ge-0/0/0.0;
\
                         }}
\
                     }}
\
                     security-zone untrust {{
\
                         screen untrust-screen;
\
                         interfaces {{
\
                             ge-0/0/1.0 {{
\
                                 host-inbound-traffic {{
\
                                     system-services {{
\
                                         dhcp;
\
                                         tftp;
\
                                     }}
\
                                 }}
\
                             }}
\
                         }}
\
                     }}
\
                 }}
\
                 policies {{
\
                     from-zone trust to-zone untrust {{
\
                         policy trust-to-untrust {{
\
                             match {{
\
                                 source-address any;
\
                                 destination-address any;
\
                                 application any;
\
                             }}
\
                             then {{
\
                                 permit;
\
                             }}
\
                         }}
\
                     }}
\
                 }}
\
             }}
\
             interfaces {{
\
                 ge-0/0/0 {{
\
                     unit 0 {{
\
                         family inet {{
\
                             address 192.168.1.1/24;
\
                         }}
\
                     }}
\
                 }}
\
                 ge-0/0/1 {{
\
                     unit 0 {{
\
                         family inet {{
\
                             dhcp;
\
                         }}
\
                     }}
\
                 }}
\
             }}
\
             routing-options {{
\
                 static {{
\
                     route 0.0.0.0/0 next-hop 192.168.1.254;
\
                 }}
\
                 autonomous-system 65001;
\
             }}
\
             protocols {{
\
                 bgp {{
\
                     group ebgp {{
\
                         type external;
\
                         neighbor 192.168.1.254 {{
\
                             peer-as 65000;
\
                         }}
\
                     }}
\
                 }}
\
             }}

",
            self.username.as_ref().unwrap_or(&"admin".to_string()),
            self.hostname
        )
    }

    fn show_interfaces(&self, detail: Option<&str>) -> String {
        if detail == Some("terse") {
            "Interface               Admin Link Proto    Local                 Remote
\
             ge-0/0/0                up    up
\
             ge-0/0/0.0              up    up   inet     192.168.1.1/24
\
             ge-0/0/1                up    down
\
             ge-0/0/1.0              up    down inet
\
             lo0                     up    up
\
             lo0.16384               up    up   inet
".to_string()
        } else {
            "Physical interface: ge-0/0/0, Enabled, Physical link is Up
\
               Interface index: 148, SNMP ifIndex: 520
\
               Link-level type: Ethernet, MTU: 1514, Speed: 1000mbps, BPDU Error: None,
\
               MAC-REWRITE Error: None, Loopback: Disabled, Source filtering: Disabled,
\
               Flow control: Enabled
\
               Device flags   : Present Running
\
               Interface flags: SNMP-Traps Internal: 0x4000
\
               Link flags     : None
\
               CoS queues     : 8 supported, 8 maximum usable queues
\
               Current address: 00:05:86:71:1a:c0, Hardware address: 00:05:86:71:1a:c0
\
               Last flapped   : 2024-01-15 10:30:00 UTC (42w3d 12:34 ago)
\
               Input rate     : 1024 bps (2 pps)
\
               Output rate    : 2048 bps (3 pps)
\
             
\
             Physical interface: ge-0/0/1, Enabled, Physical link is Down
\
               Interface index: 149, SNMP ifIndex: 521
\
               Link-level type: Ethernet, MTU: 1514, Speed: 1000mbps, BPDU Error: None,
\
               MAC-REWRITE Error: None, Loopback: Disabled, Source filtering: Disabled,
\
               Flow control: Enabled
\
               Device flags   : Present Running Down
\
               Interface flags: Hardware-Down SNMP-Traps Internal: 0x4000
\
               Link flags     : None
\
               Current address: 00:05:86:71:1a:c1, Hardware address: 00:05:86:71:1a:c1
\
               Last flapped   : Never
".to_string()
        }
    }

    fn show_route(&self, detail: Option<&str>) -> String {
        if detail == Some("summary") {
            "Autonomous system number: 65001
\
             Router ID: 192.168.1.1
\
             
\
             inet.0: 3 destinations, 3 routes (3 active, 0 holddown, 0 hidden)
\
                       Direct:      1 routes,      1 active
\
                        Local:      1 routes,      1 active
\
                       Static:      1 routes,      1 active
".to_string()
        } else {
            "inet.0: 3 destinations, 3 routes (3 active, 0 holddown, 0 hidden)
\
             + = Active Route, - = Last Active, * = Both
\
             
\
             0.0.0.0/0          *[Static/5] 42w3d 12:34:56
\
                                 >  to 192.168.1.254 via ge-0/0/0.0
\
             192.168.1.0/24     *[Direct/0] 42w3d 12:34:56
\
                                 >  via ge-0/0/0.0
\
             192.168.1.1/32     *[Local/0] 42w3d 12:34:56
\
                                     Local via ge-0/0/0.0
".to_string()
        }
    }

    fn show_bgp(&self, subcommand: Option<&str>) -> String {
        match subcommand {
            Some("summary") => {
                "Groups: 1 Peers: 1 Down peers: 0
\
                 Table          Tot Paths  Act Paths Suppressed    History Damp State    Pending
\
                 inet.0
\
                                        0          0          0          0          0          0
\
                 Peer                     AS      InPkt     OutPkt    OutQ   Flaps Last Up/Dwn State|#Active/Received/Accepted/Damped...
\
                 192.168.1.254         65000        123        456       0       0     42:34:56 Establ
\
                   inet.0: 0/0/0/0
".to_string()
            }
            Some("neighbor") => {
                "Peer: 192.168.1.254+179 AS 65000 Local: 192.168.1.1+52341 AS 65001
\
                   Group: ebgp                  Routing-Instance: master
\
                   Forwarding routing-instance: master
\
                   Type: External    State: Established    Flags: <Sync>
\
                   Last State: OpenConfirm   Last Event: RecvKeepAlive
\
                   Last Error: None
\
                   Options: <Preference LocalAddress HoldTime PeerAS Refresh>
\
                   Holdtime: 90 Preference: 170 Local AS: 65001 Local System AS: 0
\
                   Number of flaps: 0
\
                   Peer ID: 192.168.1.254   Local ID: 192.168.1.1       Active Holdtime: 90
\
                   Keepalive Interval: 30         Group index: 0    Peer index: 0
\
                   BFD: disabled, down
\
                   Local Interface: ge-0/0/0.0
\
                   NLRI for restart configured on peer: inet-unicast
\
                   NLRI advertised by peer: inet-unicast
\
                   NLRI for this session: inet-unicast
\
                   Peer supports Refresh capability (2)
\
                   Table inet.0 Bit: 10000
\
                     RIB State: BGP restart is complete
\
                     Send state: in sync
\
                     Active prefixes:              0
\
                     Received prefixes:            0
\
                     Accepted prefixes:            0
\
                     Suppressed due to damping:    0
\
                     Advertised prefixes:          1
\
                   Last traffic (seconds): Received 15   Sent 28   Checked 42
\
                   Input messages:  Total 123    Updates 0        Refreshes 0      Octets 2345
\
                   Output messages: Total 456    Updates 1        Refreshes 0      Octets 8910
".to_string()
            }
            _ => {
                "Groups: 1 Peers: 1 Down peers: 0
\
                 Peer                     AS      InPkt     OutPkt    OutQ   Flaps Last Up/Dwn State|#Active/Received/Accepted/Damped...
\
                 192.168.1.254         65000        123        456       0       0     42:34:56 Establ
".to_string()
            }
        }
    }

    fn show_chassis(&self, subcommand: Option<&str>) -> String {
        match subcommand {
            Some("hardware") => {
                "Hardware inventory:
\
                 Item             Version  Part number  Serial number     Description
\
                 Chassis                                JN123456789ABC    SRX300
\
                 Routing Engine 0          BUILTIN      BUILTIN           RE-SRX300
\
                 FPC 0            REV 28   750-054321   JN123456789       FPC
\
                   PIC 0                   BUILTIN      BUILTIN           8x GE BASE-T
\
                     Xcvr 0       REV 01   740-011234   ABC12345          GE-T
\
                 Power Supply 0   REV 03   740-054321   1AB123456         PS 60W AC
".to_string()
            }
            Some("alarms") => {
                "No alarms currently active
".to_string()
            }
            Some("environment") => {
                "Class Item                           Status     Measurement
\
                 Temp  CPU Die Temp                    OK         40 degrees C / 104 degrees F
\
                 Fans  Fan 1                           OK         Spinning at normal speed
\
                 Power DC 1                            OK
".to_string()
            }
            _ => {
                "                     ^
syntax error, expecting <command>.
".to_string()
            }
        }
    }

    fn show_system(&self, subcommand: Option<&str>) -> String {
        match subcommand {
            Some("uptime") => {
                "Current time: 2024-01-15 15:30:00 UTC
\
                 Time Source:  NTP CLOCK
\
                 System booted: 2023-03-01 10:00:00 UTC (42w3d 05:30 ago)
\
                 Protocols started: 2023-03-01 10:05:30 UTC (42w3d 05:24:30 ago)
\
                 Last configured: 2024-01-15 10:30:00 UTC (05:00:00 ago) by admin
\
                 5:30PM  up 297 days,  5:30, 1 user, load averages: 0.12, 0.15, 0.18
".to_string()
            }
            Some("users") => {
                format!(
                    " 5:30PM  up 297 days,  5:30, 1 user, load averages: 0.12, 0.15, 0.18
\
                     USER     TTY      FROM                              LOGIN@  IDLE WHAT
\
                     {}      pts/0    192.168.1.100                     3:30PM     0 cli
",
                    self.username.as_ref().unwrap_or(&"admin".to_string())
                )
            }
            Some("processes") => {
                "last pid:  9876;  load averages:  0.12,  0.15,  0.18  up 297+05:30:00    17:30:00
\
                 128 processes: 2 running, 126 sleeping
\
                 
\
                 PID USERNAME     PRI NICE   SIZE    RES STATE   C   TIME    WCPU COMMAND
\
                 1234 root         96    0  123M  45M sleep   0  12:34  0.00% mgd
\
                 2345 root         96    0   78M  23M sleep   0   8:56  0.00% rpd
\
                 3456 root         96    0   56M  12M sleep   0   4:23  0.00% chassisd
\
                 4567 root         96    0   34M   8M sleep   0   2:15  0.00% eventd
".to_string()
            }
            Some("storage") => {
                "Filesystem              Size       Used      Avail  Capacity   Mounted on
\
                 /dev/ada0s1a            2.0G       890M       980M        48%  /
\
                 devfs                   1.0K       1.0K         0B       100%  /dev
\
                 /dev/md0                 40M       1.5M        35M         4%  /mfs
\
                 /var/jail               4.0G       1.2G       2.5G        32%  /var/jail
".to_string()
            }
            _ => {
                "                     ^
syntax error, expecting <command>.
".to_string()
            }
        }
    }

    fn show_arp(&self) -> String {
        "MAC Address       Address         Name                      Interface           Flags
\
         00:05:86:71:1a:c0 192.168.1.1     192.168.1.1               ge-0/0/0.0          none
\
         aa:bb:11:22:cc:dd 192.168.1.254   192.168.1.254             ge-0/0/0.0          none
\
         bb:cc:22:33:dd:ee 192.168.1.100   192.168.1.100             ge-0/0/0.0          none
\
         Total entries: 3
".to_string()
    }

    fn show_ethernet_switching(&self) -> String {
        "Ethernet-switching table: 3 entries
\
         
\
           VLAN              MAC address       Type         Age Interfaces
\
           default           00:05:86:71:1a:c0 Learn          0 ge-0/0/0.0
\
           default           aa:bb:11:22:cc:dd Learn         42 ge-0/0/0.0
\
           default           bb:cc:22:33:dd:ee Learn         15 ge-0/0/0.0
".to_string()
    }

    fn show_log(&self, _file: Option<&str>) -> String {
        "Jan 15 15:29:45 router mgd[1234]: UI_CMDLINE_READ_LINE: User 'admin', command 'show log messages '
\
         Jan 15 15:25:12 router mgd[1234]: UI_COMMIT_COMPLETED: commit complete
\
         Jan 15 15:25:10 router mgd[1234]: UI_COMMIT: User 'admin' requested 'commit' operation
\
         Jan 15 15:20:00 router rpd[2345]: bgp_peer_route_refresh: KEEPALIVE message from 192.168.1.254 (External AS 65000)
\
         Jan 15 15:15:30 router chassisd[3456]: CHASSISD_SNMP_TRAP: SNMP trap generated
".to_string()
    }

    fn show_security(&self, subcommand: Option<&str>) -> String {
        match subcommand {
            Some("zones") => {
                "Security zone: trust
\
                   Send reset for non-SYN session TCP packets: Off
\
                   Policy configurable: Yes
\
                   Interfaces bound: 1
\
                     ge-0/0/0.0
\
                 
\
                 Security zone: untrust
\
                   Send reset for non-SYN session TCP packets: Off
\
                   Screen: untrust-screen
\
                   Policy configurable: Yes
\
                   Interfaces bound: 1
\
                     ge-0/0/1.0
".to_string()
            }
            Some("policies") => {
                "From zone: trust, To zone: untrust
\
                   Policy: trust-to-untrust, State: enabled, Index: 4, Sequence number: 1
\
                     Source addresses: any
\
                     Destination addresses: any
\
                     Applications: any
\
                     Action: permit
".to_string()
            }
            Some("flow") => {
                "Session ID: 12345, Policy name: trust-to-untrust/4, Timeout: 1800, Valid
\
                   In: 192.168.1.100/52341 --> 8.8.8.8/53;tcp, Conn Tag: 0x0, If: ge-0/0/0.0, Pkts: 123, Bytes: 12345,
\
                   Out: 8.8.8.8/53 --> 192.168.1.100/52341;tcp, Conn Tag: 0x0, If: ge-0/0/1.0, Pkts: 234, Bytes: 23456,
\
                 Total sessions: 1
".to_string()
            }
            _ => {
                "                     ^
syntax error, expecting <command>.
".to_string()
            }
        }
    }
}

#[async_trait::async_trait]
impl RouterCli for JuniperJunos {
    async fn handle_command(&mut self, command: &str) -> String {
        let cmd = command.trim();

        if cmd.is_empty() {
            return String::new();
        }

        info!("JunOS command: {} (mode: {:?})", cmd, self.mode);

        match self.mode {
            JunosMode::Operational => {
                if cmd == "configure" || cmd == "edit" {
                    self.mode = JunosMode::Configuration;
                    "Entering configuration mode

[edit]
".to_string()
                } else if cmd.starts_with("show ") {
                    self.handle_show_command(&cmd[5..])
                } else if cmd == "exit" || cmd == "quit" {
                    "
".to_string()
                } else if cmd.starts_with("ping ") {
                    "PING 8.8.8.8 (8.8.8.8): 56 data bytes
\
                     64 bytes from 8.8.8.8: icmp_seq=0 ttl=57 time=10.123 ms
\
                     64 bytes from 8.8.8.8: icmp_seq=1 ttl=57 time=10.456 ms
\
                     
\
                     --- 8.8.8.8 ping statistics ---
\
                     2 packets transmitted, 2 packets received, 0% packet loss
\
                     round-trip min/avg/max/stddev = 10.123/10.290/10.456/0.167 ms
".to_string()
                } else if cmd.starts_with("traceroute ") {
                    "traceroute to 8.8.8.8 (8.8.8.8), 30 hops max, 40 byte packets
\
                     1  192.168.1.254 (192.168.1.254)  1.234 ms  1.123 ms  1.056 ms
\
                     2  10.0.0.1 (10.0.0.1)  5.678 ms  5.567 ms  5.456 ms
\
                     3  8.8.8.8 (8.8.8.8)  10.123 ms  10.234 ms  10.345 ms
".to_string()
                } else if cmd == "?" || cmd == "help" {
                    self.get_help()
                } else {
                    format!("                     ^
syntax error.
")
                }
            }
            JunosMode::Configuration => {
                if cmd == "exit" || cmd == "quit" {
                    if self.config_path.is_empty() {
                        self.mode = JunosMode::Operational;
                        "Exiting configuration mode

".to_string()
                    } else {
                        self.config_path.pop();
                        format!("
[edit{}]
", self.get_config_path_str())
                    }
                } else if cmd == "top" {
                    self.config_path.clear();
                    "
[edit]
".to_string()
                } else if cmd.starts_with("edit ") {
                    let path = cmd[5..].trim();
                    self.config_path.push(path.to_string());
                    format!("
[edit{}]
", self.get_config_path_str())
                } else if cmd == "show" || cmd == "show configuration" {
                    self.show_configuration()
                } else if cmd.starts_with("set ") {
                    String::new() // Accept set commands silently
                } else if cmd.starts_with("delete ") {
                    String::new() // Accept delete commands silently
                } else if cmd == "commit" {
                    "commit complete
".to_string()
                } else if cmd == "commit check" {
                    "configuration check succeeds
".to_string()
                } else if cmd == "rollback" {
                    "load complete
".to_string()
                } else if cmd == "?" || cmd == "help" {
                    self.get_config_help()
                } else {
                    String::new()
                }
            }
        }
    }

    fn get_prompt(&self) -> String {
        match self.mode {
            JunosMode::Operational => {
                format!("{}@{}> ", self.username.as_ref().unwrap_or(&"admin".to_string()), self.hostname)
            }
            JunosMode::Configuration => {
                format!("{}@{}# ", self.username.as_ref().unwrap_or(&"admin".to_string()), self.hostname)
            }
        }
    }

    fn get_banner(&self) -> String {
        format!(
            "
\
             --- JUNOS 20.4R3.8 built 2021-02-25 18:35:56 UTC
\
             
"
        )
    }
}

impl JuniperJunos {
    fn get_config_path_str(&self) -> String {
        if self.config_path.is_empty() {
            String::new()
        } else {
            format!(" {}", self.config_path.join(" "))
        }
    }

    fn get_help(&self) -> String {
        "Main mode commands:
\
           clear                Clear information in the system
\
           configure            Manipulate software configuration information
\
           file                 Perform file operations
\
           help                 Provide help information
\
           monitor              Show real-time debugging information
\
           mtrace               Trace multicast path from source to receiver
\
           ping                 Ping remote target
\
           quit                 Exit the management session
\
           request              Make system-level requests
\
           restart              Restart software process
\
           set                  Set CLI properties
\
           show                 Show information about the system
\
           ssh                  Start secure shell on another host
\
           start                Start shell
\
           telnet               Telnet to another host
\
           test                 Perform diagnostic debugging
\
           traceroute           Trace route to remote host
".to_string()
    }

    fn get_config_help(&self) -> String {
        "Configuration mode commands:
\
           activate             Remove the inactive tag from a statement
\
           annotate             Add a comment to a statement
\
           commit               Commit current set of changes
\
           copy                 Copy a statement
\
           deactivate           Add the inactive tag to a statement
\
           delete               Delete a data element
\
           edit                 Edit a sub-element
\
           exit                 Exit from this level
\
           help                 Provide help information
\
           insert               Insert a new ordered data element
\
           load                 Load configuration from ASCII file
\
           quit                 Quit from this level
\
           rename               Rename a statement
\
           replace              Replace a data element
\
           rollback             Roll back database to last committed version
\
           run                  Run an operational-mode command
\
           save                 Save configuration to ASCII file
\
           set                  Set a parameter
\
           show                 Show a parameter
\
           status               Show users currently editing configuration
\
           top                  Exit to top level of configuration
\
           up                   Exit one level of configuration
\
           wildcard             Wildcard operations
".to_string()
    }
}
