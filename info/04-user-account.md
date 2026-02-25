# 4. USER ACCOUNT ENDPOINTS

## Overview
User account endpoints provide access to perpetuals positions, margin information, balances, account health, and trading limits.

---

## 4.1 `clearinghouseState`
**Description:** User's perpetuals account summary — positions, margins, account value.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"clearinghouseState"` | Yes |
| `user` | `string` | Yes |
| `dex` | `string` | No |

**Response Struct:**
```typescript
{
  assetPositions: Array<{
    position: {
      coin: string,
      cumFunding: { allTime: string, sinceChange: string, sinceOpen: string },
      entryPx: string,
      leverage: { type: string, value: string, rawUsd: string },
      liquidationPx: string,
      marginUsed: string,
      maxLeverage: number,
      positionValue: string,
      returnOnEquity: string,
      szi: string,
      unrealizedPnl: string
    },
    type: string
  }>,
  crossMaintenanceMarginUsed: string,
  crossMarginSummary: {
    accountValue: string,
    totalMarginUsed: string,
    totalNtlPos: string,
    totalRawUsd: string
  },
  marginSummary: {
    accountValue: string,
    totalMarginUsed: string,
    totalNtlPos: string,
    totalRawUsd: string
  },
  time: number,
  withdrawable: string
}
```

**Example Request:**
```json
{
  "type": "clearinghouseState",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "assetPositions": [
    {
      "position": {
        "coin": "BTC",
        "cumFunding": {
          "allTime": "-100.50",
          "sinceChange": "-10.25",
          "sinceOpen": "-50.75"
        },
        "entryPx": "42000.00",
        "leverage": { "type": "cross", "value": "5", "rawUsd": "210000.00" },
        "liquidationPx": "38000.00",
        "marginUsed": "8400.00",
        "maxLeverage": 40,
        "positionValue": "42500.00",
        "returnOnEquity": "0.05",
        "szi": "1.0",
        "unrealizedPnl": "500.00"
      },
      "type": "perp"
    }
  ],
  "crossMaintenanceMarginUsed": "425.00",
  "crossMarginSummary": {
    "accountValue": "100000.00",
    "totalMarginUsed": "8400.00",
    "totalNtlPos": "42500.00",
    "totalRawUsd": "42500.00"
  },
  "marginSummary": {
    "accountValue": "100000.00",
    "totalMarginUsed": "8400.00",
    "totalNtlPos": "42500.00",
    "totalRawUsd": "42500.00"
  },
  "time": 1708123456789,
  "withdrawable": "91600.00"
}
```

---

## 4.2 `batchClearinghouseStates`
**Description:** Batch fetch perpetual account summaries for multiple users.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"batchClearinghouseStates"` | Yes |
| `users` | `Array<string>` | Yes |

**Response:** Array of `clearinghouseState` objects.

**Example Request:**
```json
{
  "type": "batchClearinghouseStates",
  "users": ["0x123abc...", "0x456def...", "0x789ghi..."]
}
```

---

## 4.3 `activeAssetData`
**Description:** User's active asset trading data (leverage, max trade sizes).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"activeAssetData"` | Yes |
| `user` | `string` | Yes |
| `coin` | `string` | Yes |

**Response Struct:**
```typescript
{
  user: string,
  coin: string,
  leverage: { type: string, value: string, rawUsd: string },
  maxTradeSzs: Array<string>,
  availableToTrade: Array<string>,
  markPx: string
}
```

**Example Request:**
```json
{
  "type": "activeAssetData",
  "user": "0x123abc456def789...",
  "coin": "BTC"
}
```

**Example Response:**
```json
{
  "user": "0x123abc456def789...",
  "coin": "BTC",
  "leverage": { "type": "cross", "value": "10", "rawUsd": "420000.00" },
  "maxTradeSzs": ["5.0", "10.0"],
  "availableToTrade": ["5.0"],
  "markPx": "42500.00"
}
```

---

## 4.4 `openOrders`
**Description:** User's open orders (perps + spot).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"openOrders"` | Yes |
| `user` | `string` | Yes |
| `dex` | `string` | No |

**Response Struct:**
```typescript
Array<{
  coin: string,
  limitPx: string,
  oid: number,
  side: string,
  sz: string,
  timestamp: number
}>
```

**Example Request:**
```json
{
  "type": "openOrders",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "coin": "BTC",
    "limitPx": "42600.00",
    "oid": 12345,
    "side": "B",
    "sz": "0.5",
    "timestamp": 1708123200000
  },
  {
    "coin": "ETH",
    "limitPx": "2400.00",
    "oid": 12346,
    "side": "S",
    "sz": "5.0",
    "timestamp": 1708123300000
  }
]
```

---

## 4.5 `frontendOpenOrders`
**Description:** Open orders with frontend-specific metadata (trigger orders, TP/SL, etc.).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"frontendOpenOrders"` | Yes |
| `user` | `string` | Yes |
| `dex` | `string` | No |

**Response Struct:**
```typescript
Array<{
  coin: string,
  limitPx: string,
  oid: number,
  side: string,
  sz: string,
  timestamp: number,
  isPositionTpsl: boolean,
  isTrigger: boolean,
  orderType: string,
  origSz: string,
  reduceOnly: boolean,
  triggerCondition: string,
  triggerPx: string,
  cloid?: string
}>
```

**Example Request:**
```json
{
  "type": "frontendOpenOrders",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "coin": "BTC",
    "limitPx": "42600.00",
    "oid": 12345,
    "side": "B",
    "sz": "0.5",
    "timestamp": 1708123200000,
    "isPositionTpsl": false,
    "isTrigger": false,
    "orderType": "limit",
    "origSz": "0.5",
    "reduceOnly": false,
    "triggerCondition": "",
    "triggerPx": "",
    "cloid": "user-order-123"
  },
  {
    "coin": "ETH",
    "limitPx": "2300.00",
    "oid": 12347,
    "side": "S",
    "sz": "5.0",
    "timestamp": 1708123400000,
    "isPositionTpsl": true,
    "isTrigger": true,
    "orderType": "trigger",
    "origSz": "5.0",
    "reduceOnly": true,
    "triggerCondition": "above",
    "triggerPx": "2350.00"
  }
]
```

---

## 4.6 `orderStatus`
**Description:** Status of a specific order.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"orderStatus"` | Yes |
| `user` | `string` | Yes |
| `oid` | `number` | Yes |

**Response Struct:**
```typescript
{
  status: string,
  order: { /* order fields */ },
  statusTimestamp: number
}
```

**Example Request:**
```json
{
  "type": "orderStatus",
  "user": "0x123abc456def789...",
  "oid": 12345
}
```

**Example Response:**
```json
{
  "status": "open",
  "order": {
    "coin": "BTC",
    "limitPx": "42600.00",
    "oid": 12345,
    "side": "B",
    "sz": "0.5"
  },
  "statusTimestamp": 1708123200000
}
```

---

## 4.7 `historicalOrders`
**Description:** User's historical orders.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"historicalOrders"` | Yes |
| `user` | `string` | Yes |

**Response:** Array of order objects with `status` and `statusTimestamp`.

**Example Request:**
```json
{
  "type": "historicalOrders",
  "user": "0x123abc456def789..."
}
```

---

## 4.8 `userFees`
**Description:** User's fee schedule and volume data.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userFees"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  dailyVolume: string,
  feeSchedule: object,
  userCrossRate: string,
  userAddRate: string,
  activeReferralDiscount: string,
  trial: object,
  stakingDetails: object
}
```

**Example Request:**
```json
{
  "type": "userFees",
  "user": "0x123abc456def789..."
}
```

---

## 4.9 `userRateLimit`
**Description:** User's API rate limit status.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userRateLimit"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  cumVlm: string,
  nRequestsUsed: number,
  nRequestsCap: number,
  nRequestsSurplus: number
}
```

**Example Request:**
```json
{
  "type": "userRateLimit",
  "user": "0x123abc456def789..."
}
```

---

## 4.10 `maxBuilderFee`
**Description:** Max builder fee between user and builder.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"maxBuilderFee"` | Yes |
| `user` | `string` | Yes |
| `builder` | `string` | Yes |

**Response:** `number` (tenths of basis points).

**Example Request:**
```json
{
  "type": "maxBuilderFee",
  "user": "0x123abc456def789...",
  "builder": "0x987fed..."
}
```

---

## 4.11 `liquidatable`
**Description:** Check if user's positions are at liquidation risk.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"liquidatable"` | Yes |
| `user` | `string` | Yes |

**Response:** Liquidation status, leverage ratios, margin usage, account health.

**Example Request:**
```json
{
  "type": "liquidatable",
  "user": "0x123abc456def789..."
}
```

---

## Usage Notes

- **Leverage Types**: `cross` (account-wide) vs `isolated` (per-position)
- **Withdrawable**: Maximum amount that can be withdrawn without affecting positions
- **Margin Used**: Sum of margin across all positions
- **Cumulative Funding**: All-time, since last change, since entry
- **Frontend Orders**: Include trigger conditions and position TP/SL info
- **Order IDs (oid)**: Unique per user, stable across API calls
