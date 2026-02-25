# 5. USER ORDERS & TRADES ENDPOINTS

## Overview
User orders and trades endpoints provide detailed information about executed fills, order history, TWAP executions, and historical order status.

---

## 5.1 `userFills`
**Description:** User's executed trades/fills.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userFills"` | Yes |
| `user` | `string` | Yes |
| `aggregateByTime` | `boolean` | No |

**Response Struct:**
```typescript
Array<{
  closedPnl: string,
  coin: string,
  crossed: boolean,
  dir: string,
  fee: string,
  feeToken: number,
  hash: string,
  oid: number,
  px: string,
  side: string,
  sz: string,
  time: number,
  tid: number
}>
```

**Example Request:**
```json
{
  "type": "userFills",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "closedPnl": "250.00",
    "coin": "BTC",
    "crossed": false,
    "dir": "Long",
    "fee": "42.50",
    "feeToken": 0,
    "hash": "0xabc123...",
    "oid": 12345,
    "px": "42500.00",
    "side": "B",
    "sz": "1.0",
    "time": 1708123456789,
    "tid": 1001
  },
  {
    "closedPnl": "0.00",
    "coin": "ETH",
    "crossed": false,
    "dir": "Short",
    "fee": "15.75",
    "feeToken": 0,
    "hash": "0xdef456...",
    "oid": 12346,
    "px": "2350.00",
    "side": "S",
    "sz": "5.0",
    "time": 1708123500000,
    "tid": 1002
  }
]
```

---

## 5.2 `userFillsByTime`
**Description:** User's fills within a time range (max 2000 fills).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userFillsByTime"` | Yes |
| `user` | `string` | Yes |
| `startTime` | `number` (ms) | Yes |
| `endTime` | `number` (ms) | No |
| `aggregateByTime` | `boolean` | No |

**Response:** Same struct as `userFills`.

**Example Request:**
```json
{
  "type": "userFillsByTime",
  "user": "0x123abc456def789...",
  "startTime": 1708000000000,
  "endTime": 1708100000000
}
```

**Example Response:**
```json
[
  {
    "closedPnl": "250.00",
    "coin": "BTC",
    "crossed": false,
    "dir": "Long",
    "fee": "42.50",
    "feeToken": 0,
    "hash": "0xabc123...",
    "oid": 12345,
    "px": "42500.00",
    "side": "B",
    "sz": "1.0",
    "time": 1708050000000,
    "tid": 1001
  }
]
```

---

## 5.3 `userTwapSliceFills`
**Description:** TWAP order slice fill executions.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userTwapSliceFills"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  fill: {
    closedPnl: string,
    coin: string,
    crossed: boolean,
    dir: string,
    fee: string,
    feeToken: number,
    hash: string,
    oid: number,
    px: string,
    side: string,
    sz: string,
    time: number,
    tid: number
  },
  twapId: number
}>
```

**Example Request:**
```json
{
  "type": "userTwapSliceFills",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "fill": {
      "closedPnl": "0.00",
      "coin": "BTC",
      "crossed": false,
      "dir": "Long",
      "fee": "10.50",
      "feeToken": 0,
      "hash": "0xabc123...",
      "oid": 12350,
      "px": "42500.00",
      "side": "B",
      "sz": "0.25",
      "time": 1708123456789,
      "tid": 2001
    },
    "twapId": 1
  },
  {
    "fill": {
      "closedPnl": "0.00",
      "coin": "BTC",
      "crossed": false,
      "dir": "Long",
      "fee": "10.50",
      "feeToken": 0,
      "hash": "0xdef456...",
      "oid": 12350,
      "px": "42510.00",
      "side": "B",
      "sz": "0.25",
      "time": 1708123500000,
      "tid": 2002
    },
    "twapId": 1
  }
]
```

---

## 5.4 `orderStatus`
**Description:** Current status of a specific order.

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
  order: {
    coin: string,
    limitPx: string,
    oid: number,
    side: string,
    sz: string,
    timestamp: number
  },
  statusTimestamp: number
}
```

**Status Values:** `open`, `filled`, `canceled`, `expired`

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
  "status": "filled",
  "order": {
    "coin": "BTC",
    "limitPx": "42500.00",
    "oid": 12345,
    "side": "B",
    "sz": "1.0",
    "timestamp": 1708123456789
  },
  "statusTimestamp": 1708123460000
}
```

---

## 5.5 `historicalOrders`
**Description:** User's historical orders (all statuses).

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

**Example Response:**
```json
[
  {
    "order": {
      "coin": "BTC",
      "limitPx": "42500.00",
      "oid": 12345,
      "side": "B",
      "sz": "1.0",
      "timestamp": 1708123200000
    },
    "status": "filled",
    "statusTimestamp": 1708123456789
  },
  {
    "order": {
      "coin": "ETH",
      "limitPx": "2400.00",
      "oid": 12346,
      "side": "S",
      "sz": "5.0",
      "timestamp": 1708123300000
    },
    "status": "canceled",
    "statusTimestamp": 1708123350000
  },
  {
    "order": {
      "coin": "SOL",
      "limitPx": "200.00",
      "oid": 12347,
      "side": "B",
      "sz": "10.0",
      "timestamp": 1708123400000
    },
    "status": "open",
    "statusTimestamp": 1708123400000
  }
]
```

---

## 5.6 `userFunding`
**Description:** User's funding payment history.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userFunding"` | Yes |
| `user` | `string` | Yes |
| `startTime` | `number` (ms) | Yes |
| `endTime` | `number` (ms) | No |

**Response Struct:**
```typescript
Array<{
  delta: {
    coin: string,
    fundingRate: string,
    szi: string,
    type: string,
    usdc: string,
    nSamples: number
  },
  hash: string,
  time: number
}>
```

**Example Request:**
```json
{
  "type": "userFunding",
  "user": "0x123abc456def789...",
  "startTime": 1708000000000
}
```

**Example Response:**
```json
[
  {
    "delta": {
      "coin": "BTC",
      "fundingRate": "0.00001",
      "szi": "1.0",
      "type": "funding",
      "usdc": "-10.00",
      "nSamples": 1
    },
    "hash": "0xabc123...",
    "time": 1708003600000
  },
  {
    "delta": {
      "coin": "ETH",
      "fundingRate": "0.000008",
      "szi": "5.0",
      "type": "funding",
      "usdc": "-20.00",
      "nSamples": 1
    },
    "hash": "0xdef456...",
    "time": 1708003600000
  }
]
```

---

## 5.7 `userNonFundingLedgerUpdates`
**Description:** All non-funding ledger entries (deposits, withdrawals, liquidations, transfers, spot trading, etc.).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userNonFundingLedgerUpdates"` | Yes |
| `user` | `string` | Yes |
| `startTime` | `number` (ms) | Yes |
| `endTime` | `number` (ms) | No |

**Response:** Same structure as `userFunding` with different `delta.type` values.

**Delta Types:** `deposit`, `withdrawal`, `transfer`, `liquidation`, `spotTrade`, `fee`, etc.

**Example Request:**
```json
{
  "type": "userNonFundingLedgerUpdates",
  "user": "0x123abc456def789...",
  "startTime": 1708000000000
}
```

**Example Response:**
```json
[
  {
    "delta": {
      "coin": "USDC",
      "fundingRate": "0.0",
      "szi": "0",
      "type": "deposit",
      "usdc": "50000.00",
      "nSamples": 1
    },
    "hash": "0xabc123...",
    "time": 1708000000000
  },
  {
    "delta": {
      "coin": "USDC",
      "fundingRate": "0.0",
      "szi": "0",
      "type": "transfer",
      "usdc": "-1000.00",
      "nSamples": 1
    },
    "hash": "0xdef456...",
    "time": 1708050000000
  },
  {
    "delta": {
      "coin": "BTC",
      "fundingRate": "0.0",
      "szi": "0",
      "type": "liquidation",
      "usdc": "-5000.00",
      "nSamples": 1
    },
    "hash": "0x123def...",
    "time": 1708080000000
  }
]
```

---

## Usage Notes

- **Closed PnL**: Realized profit/loss from closed positions
- **Fee Token**: Index of token fee paid in (0 = USDC)
- **Hash**: Transaction hash for the fill
- **TID (Trade ID)**: Unique identifier for each fill execution
- **TWAP Slices**: Sliced fills from a single TWAP order grouped by `twapId`
- **Funding**: Negative = paid (long), Positive = received (short)
- **Time Range**: Both funding and ledger endpoints support time filtering; useful for pagination
- **Aggregation**: `aggregateByTime=true` groups fills by time interval
