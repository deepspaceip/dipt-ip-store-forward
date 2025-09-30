# AB
New-VMSwitch -Name "STOREFWD-AB" -SwitchType Internal
New-NetIPAddress -InterfaceAlias "vEthernet (STOREFWD-AB)" `
  -IPAddress 172.20.0.1 -PrefixLength 24 `
  -DefaultGateway 172.20.0.2
New-NetIPAddress -InterfaceAlias "vEthernet (STOREFWD-AB)" `
  -IPAddress fc00::1 -PrefixLength 64 `
  -AddressFamily IPv6

# BC
New-VMSwitch -Name "STOREFWD-BC" -SwitchType Internal
New-NetIPAddress -InterfaceAlias "vEthernet (STOREFWD-BC)" `
  -IPAddress 172.21.0.1 -PrefixLength 24 `
  -DefaultGateway 172.21.0.2
New-NetIPAddress -InterfaceAlias "vEthernet (STOREFWD-BC)" `
  -IPAddress fc00:1::1 -PrefixLength 64 `
  -AddressFamily IPv6
