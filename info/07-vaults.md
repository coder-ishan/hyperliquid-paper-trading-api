# 7. VAULT ENDPOINTS

## Overview
Vault endpoints provide information about managed trading vaults, follower relationships, vault performance, and user vault positions.

---

## 7.1 `vaultDetails`
**Description:** Comprehensive information about a specific vault.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"vaultDetails"` | Yes |
| `vaultAddress` | `string` | Yes |
| `user` | `string` | No |

**Response Struct:**
```typescript
{
  name: string,
  vaultAddress: string,
  leader: {
    address: string,
    name?: string
  },
  portfolio: {
    holdings: Array<{
      coin: string,
      szi: string,
      entryPx: string,
      unrealizedPnl: string
    }>,
    accountValue: string,
    totalMarginUsed: string,
    totalNtlPos: string
  },
  followers: Array<{
    address: string,
    equity: string,
    depositTime: number
  }>,
  apr: string,
  tvl: string,
  fee: string,
  performanceHistory: Array<{
    time: number,
    equity: string,
    pnl: string
  }>,
  deployTime: number,
  isPublic: boolean
}
```

**Example Request:**
```json
{
  "type": "vaultDetails",
  "vaultAddress": "0xvault123..."
}
```

**Example Response:**
```json
{
  "name": "Elite Traders Vault",
  "vaultAddress": "0xvault123...",
  "leader": {
    "address": "0x123abc456def789...",
    "name": "Pro Trader"
  },
  "portfolio": {
    "holdings": [
      {
        "coin": "BTC",
        "szi": "5.0",
        "entryPx": "40000.00",
        "unrealizedPnl": "12500.00"
      },
      {
        "coin": "ETH",
        "szi": "50.0",
        "entryPx": "2000.00",
        "unrealizedPnl": "17500.00"
      }
    ],
    "accountValue": "500000.00",
    "totalMarginUsed": "100000.00",
    "totalNtlPos": "300000.00"
  },
  "followers": [
    {
      "address": "0xfollower1...",
      "equity": "50000.00",
      "depositTime": 1707000000000
    },
    {
      "address": "0xfollower2...",
      "equity": "75000.00",
      "depositTime": 1707100000000
    }
  ],
  "apr": "0.35",
  "tvl": "500000.00",
  "fee": "0.02",
  "performanceHistory": [
    {
      "time": 1708000000000,
      "equity": "480000.00",
      "pnl": "-20000.00"
    },
    {
      "time": 1708100000000,
      "equity": "500000.00",
      "pnl": "20000.00"
    }
  ],
  "deployTime": 1706000000000,
  "isPublic": true
}
```

---

## 7.2 `vaultSummaries`
**Description:** Summary information for all available vaults.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"vaultSummaries"` | Yes |

**Response:** Array of vault summary objects.

**Summary Object:**
```typescript
{
  vaultAddress: string,
  name: string,
  leader: string,
  tvl: string,
  apr: string,
  fee: string,
  followerCount: number,
  isPublic: boolean
}
```

**Example Request:**
```json
{
  "type": "vaultSummaries"
}
```

**Example Response:**
```json
[
  {
    "vaultAddress": "0xvault123...",
    "name": "Elite Traders Vault",
    "leader": "0x123abc...",
    "tvl": "500000.00",
    "apr": "0.35",
    "fee": "0.02",
    "followerCount": 2,
    "isPublic": true
  },
  {
    "vaultAddress": "0xvault456...",
    "name": "Conservative Fund",
    "leader": "0x456def...",
    "tvl": "1000000.00",
    "apr": "0.15",
    "fee": "0.01",
    "followerCount": 5,
    "isPublic": true
  }
]
```

---

## 7.3 `leadingVaults`
**Description:** All vaults managed by a specific vault leader.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"leadingVaults"` | Yes |
| `user` | `string` | Yes |

**Response:** Array of vault objects for the specified leader.

**Example Request:**
```json
{
  "type": "leadingVaults",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "vaultAddress": "0xvault123...",
    "name": "Elite Traders Vault",
    "tvl": "500000.00",
    "apr": "0.35",
    "fee": "0.02",
    "followerCount": 2,
    "totalManagedAUM": "500000.00"
  },
  {
    "vaultAddress": "0xvault789...",
    "name": "Aggressive Growth",
    "tvl": "250000.00",
    "apr": "0.55",
    "fee": "0.03",
    "followerCount": 1,
    "totalManagedAUM": "250000.00"
  }
]
```

---

## 7.4 `userVaultEquities`
**Description:** User's equity positions across all vaults they follow.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userVaultEquities"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  vaultAddress: string,
  equity: string,
  depositTime?: number,
  withdrawalTime?: number,
  profitLoss?: string
}>
```

**Example Request:**
```json
{
  "type": "userVaultEquities",
  "user": "0xfollower1..."
}
```

**Example Response:**
```json
[
  {
    "vaultAddress": "0xvault123...",
    "equity": "55000.00",
    "depositTime": 1707000000000,
    "withdrawalTime": null,
    "profitLoss": "5000.00"
  },
  {
    "vaultAddress": "0xvault456...",
    "equity": "75000.00",
    "depositTime": 1706500000000,
    "withdrawalTime": null,
    "profitLoss": "-5000.00"
  },
  {
    "vaultAddress": "0xvault789...",
    "equity": "20000.00",
    "depositTime": 1708000000000,
    "withdrawalTime": null,
    "profitLoss": "0.00"
  }
]
```

---

## Usage Notes

- **TVL (Total Value Locked)**: Total capital in the vault from all followers + leader
- **APR**: Annualized percentage return; historical performance metric
- **Fee**: Manager fee as a percentage (deducted from profits)
- **Follower**: User who deposits capital into a vault; earns proportional returns minus fees
- **Leader**: Vault manager who trades the fund and earns performance fees
- **Equity**: User's current share value in a vault (initial deposit + PnL - fees)
- **Public vs Private**: Public vaults can accept new followers; private are invitation-only
- **Data Freshness**: `vaultSummaries` returns vaults < 2 hours old; use `vaultDetails` for most recent data
