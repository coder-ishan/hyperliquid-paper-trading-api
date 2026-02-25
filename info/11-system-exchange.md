# 11. SYSTEM & EXCHANGE ENDPOINTS

## Overview
System and exchange endpoints provide access to exchange status, operational information, validator data, and network configuration.

---

## 11.1 `exchangeStatus`
**Description:** Current operational status of the Hyperliquid exchange.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"exchangeStatus"` | Yes |

**Response Struct:**
```typescript
{
  contractAddress: string,
  isOperational: boolean,
  exchangeMode: "normal" | "maintenance" | "readonly",
  assets: Array<{
    coin: string,
    index: number,
    isActive: boolean,
    isListed: boolean,
    status: "active" | "suspended" | "delisted"
  }>,
  lastUpdate: number
}
```

**Example Request:**
```json
{
  "type": "exchangeStatus"
}
```

**Example Response:**
```json
{
  "contractAddress": "0x1234...5678",
  "isOperational": true,
  "exchangeMode": "normal",
  "assets": [
    {
      "coin": "BTC",
      "index": 0,
      "isActive": true,
      "isListed": true,
      "status": "active"
    },
    {
      "coin": "ETH",
      "index": 1,
      "isActive": true,
      "isListed": true,
      "status": "active"
    },
    {
      "coin": "MATIC",
      "index": 20,
      "isActive": false,
      "isListed": false,
      "status": "delisted"
    }
  ],
  "lastUpdate": 1708123456789
}
```

---

## 11.2 `gossipRootIps`
**Description:** Root peer IPs for the gossip network (P2P communication).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"gossipRootIps"` | Yes |

**Response Struct:**
```typescript
Array<{
  ip: string,
  port: number,
  peerId?: string,
  isHealthy: boolean
}>
```

**Example Request:**
```json
{
  "type": "gossipRootIps"
}
```

**Example Response:**
```json
[
  {
    "ip": "192.0.2.1",
    "port": 8001,
    "peerId": "node-1",
    "isHealthy": true
  },
  {
    "ip": "192.0.2.2",
    "port": 8001,
    "peerId": "node-2",
    "isHealthy": true
  },
  {
    "ip": "192.0.2.3",
    "port": 8001,
    "peerId": "node-3",
    "isHealthy": true
  }
]
```

---

## 11.3 `validatorL1Votes`
**Description:** L1 validator voting data and governance participation.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"validatorL1Votes"` | Yes |

**Response Struct:**
```typescript
Array<{
  validator: string,
  voteWeight: string,
  votedFor?: string,
  votingPower: string,
  isActive: boolean,
  lastVoteTime?: number
}>
```

**Example Request:**
```json
{
  "type": "validatorL1Votes"
}
```

**Example Response:**
```json
[
  {
    "validator": "0xvalidator1...",
    "voteWeight": "100000.00",
    "votedFor": "0xproposal123...",
    "votingPower": "500000.00",
    "isActive": true,
    "lastVoteTime": 1708100000000
  },
  {
    "validator": "0xvalidator2...",
    "voteWeight": "75000.00",
    "votedFor": "0xproposal123...",
    "votingPower": "375000.00",
    "isActive": true,
    "lastVoteTime": 1708100050000
  },
  {
    "validator": "0xvalidator3...",
    "voteWeight": "50000.00",
    "votedFor": null,
    "votingPower": "250000.00",
    "isActive": false,
    "lastVoteTime": null
  }
]
```

---

## 11.4 `marginTable`
**Description:** Margin table configuration by ID.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"marginTable"` | Yes |
| `marginTableId` | `number` | Yes |

**Response Struct:**
```typescript
{
  id: number,
  description: string,
  marginTiers: Array<{
    lowerBound: string,
    maxLeverage: number,
    maintenanceMarginRatio: string
  }>
}
```

**Example Request:**
```json
{
  "type": "marginTable",
  "marginTableId": 56
}
```

**Example Response:**
```json
{
  "id": 56,
  "description": "tiered 40x",
  "marginTiers": [
    {
      "lowerBound": "0.0",
      "maxLeverage": 40,
      "maintenanceMarginRatio": "0.025"
    },
    {
      "lowerBound": "150000000.0",
      "maxLeverage": 20,
      "maintenanceMarginRatio": "0.05"
    }
  ]
}
```

---

## 11.5 `webData2` (Convenience Aggregate)
**Description:** Aggregated user data for frontend consumption (combines multiple endpoints).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"webData2"` | Yes |
| `user` | `string` | Yes |

**Response:** Combined data from:
- clearinghouseState
- spotClearinghouseState
- openOrders
- userFees
- userAbstraction

**Example Request:**
```json
{
  "type": "webData2",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "clearinghouseState": { /* perpetuals account data */ },
  "spotState": { /* spot balances */ },
  "openOrders": [ /* all open orders */ ],
  "userFees": { /* fee information */ },
  "abstraction": "unifiedAccount"
}
```

---

## 11.6 `webData3` (Extended Convenience Aggregate)
**Description:** Extended aggregate user data (superset of webData2).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"webData3"` | Yes |
| `user` | `string` | Yes |

**Response:** Includes all webData2 fields plus:
- userRole
- subAccounts
- portfolio summary
- referral status

---

## Usage Notes

### Exchange Status
- **Operational Modes**:
  - `normal` = Full trading operations
  - `maintenance` = Scheduled downtime; read-only access
  - `readonly` = Degraded mode; no new orders
- **Asset Status**:
  - `active` = Trading normally
  - `suspended` = Temporarily halted (e.g., due to oracle issues)
  - `delisted` = No longer supported

### Gossip Network
- **P2P Communication**: Used for order propagation and state synchronization
- **Root Nodes**: Bootstrap nodes for new peers joining the network
- **Health Check**: Monitor root IPs to detect network issues
- **Redundancy**: Multiple root IPs ensure resilience

### Validator Governance
- **Voting Power**: Weight in governance decisions
- **Vote Weight**: Stake delegated to validator
- **Active Status**: Is validator currently participating?
- **Proposal Voting**: Track which proposals have consensus

### Margin Tables
- **Tiered Leverage**: Decreases max leverage as position size increases
- **Maintenance Margin**: Minimum margin required to avoid liquidation
- **Example**: BTC at tier 1 = 40x, but at tier 2 (>$150M) = 20x max
- **Risk Management**: Prevents large positions from using max leverage

### Convenience Endpoints
- **webData2**: Minimal aggregation; frontend dashboard needs
- **webData3**: Full aggregation; complete account snapshot
- **Use Case**: Reduces API calls for dashboard/UI updates
- **Trade-off**: Single call returns more data, but may be slower than targeted queries

### Operational Monitoring
```
Exchange Health → Asset Status → Network Health → Governance Status
```
- Monitor for maintenance windows
- Track suspended/delisted assets
- Verify network connectivity via gossip IPs
- Monitor governance participation
