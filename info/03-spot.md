# 3. SPOT ENDPOINTS

## Overview
Spot endpoints provide token metadata, trading pair information, market context, and user balances.

---

## 3.1 `spotMeta`
**Description:** Spot token metadata and trading pairs.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"spotMeta"` | Yes |

**Response Struct:**
```typescript
{
  tokens: Array<{
    name: string,
    szDecimals: number,
    weiDecimals: number,
    index: number,
    tokenId: string,
    isCanonical: boolean,
    evmContract: string | null,
    fullName: string | null
  }>,
  universe: Array<{
    name: string,
    tokens: [number, number],
    index: number,
    isCanonical: boolean
  }>
}
```

**Example Request:**
```json
{
  "type": "spotMeta"
}
```

**Example Response (truncated):**
```json
{
  "tokens": [
    {
      "name": "USDC",
      "szDecimals": 6,
      "weiDecimals": 6,
      "index": 0,
      "tokenId": "0x1234...",
      "isCanonical": true,
      "evmContract": "0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913",
      "fullName": "USD Coin"
    },
    {
      "name": "ETH",
      "szDecimals": 18,
      "weiDecimals": 18,
      "index": 1,
      "tokenId": "0x5678...",
      "isCanonical": true,
      "evmContract": "0x0000000000000000000000000000000000000000",
      "fullName": "Ethereum"
    }
  ],
  "universe": [
    {
      "name": "USDC-ETH",
      "tokens": [0, 1],
      "index": 0,
      "isCanonical": true
    }
  ]
}
```

---

## 3.2 `spotMetaAndAssetCtxs`
**Description:** Spot metadata + live market context.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"spotMetaAndAssetCtxs"` | Yes |

**Response:** `[<spotMeta>, Array<{ dayNtlVlm: string, markPx: string, midPx: string, prevDayPx: string }>]`

**Example Request:**
```json
{
  "type": "spotMetaAndAssetCtxs"
}
```

**Example Response (truncated):**
```json
[
  {
    "tokens": [ /* token metadata */ ],
    "universe": [ /* trading pairs */ ]
  },
  [
    {
      "dayNtlVlm": "500000000.50",
      "markPx": "2350.75",
      "midPx": "2350.50",
      "prevDayPx": "2300.00"
    }
  ]
]
```

---

## 3.3 `spotClearinghouseState`
**Description:** User's spot token balances.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"spotClearinghouseState"` | Yes |
| `user` | `string` (0x address) | Yes |

**Response Struct:**
```typescript
{
  balances: Array<{
    coin: string,
    token: number,
    hold: string,
    total: string,
    entryNtl: string
  }>
}
```

**Example Request:**
```json
{
  "type": "spotClearinghouseState",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "balances": [
    {
      "coin": "USDC",
      "token": 0,
      "hold": "1000.00",
      "total": "10000.00",
      "entryNtl": "9950.00"
    },
    {
      "coin": "ETH",
      "token": 1,
      "hold": "0.5",
      "total": "2.5",
      "entryNtl": "5875.00"
    }
  ]
}
```

---

## 3.4 `spotDeployState`
**Description:** User's spot token deployment info.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"spotDeployState"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  states: Array<{
    token: number,
    spec: object,
    fullName: string,
    spots: object,
    maxSupply: string,
    genesis: object,
    userGenesisBalances: object
  }>,
  gasAuction: {
    startTimeSeconds: number,
    durationSeconds: number,
    startGas: number,
    currentGas: number,
    endGas: number
  }
}
```

**Example Request:**
```json
{
  "type": "spotDeployState",
  "user": "0x123abc456def789..."
}
```

---

## 3.5 `spotPairDeployAuctionStatus`
**Description:** Current spot pair deployment auction status.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"spotPairDeployAuctionStatus"` | Yes |

**Response Struct:**
```typescript
{
  startTimeSeconds: number,
  durationSeconds: number,
  startGas: number,
  currentGas: number,
  endGas: number
}
```

**Example Request:**
```json
{
  "type": "spotPairDeployAuctionStatus"
}
```

**Example Response:**
```json
{
  "startTimeSeconds": 1708000000,
  "durationSeconds": 86400,
  "startGas": 1000000,
  "currentGas": 750000,
  "endGas": 500000
}
```

---

## 3.6 `tokenDetails`
**Description:** Detailed info for a specific spot token.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"tokenDetails"` | Yes |
| `tokenId` | `string` (hex) | Yes |

**Response Struct:**
```typescript
{
  name: string,
  maxSupply: string,
  totalSupply: string,
  circulatingSupply: string,
  szDecimals: number,
  weiDecimals: number,
  midPx: string,
  markPx: string,
  prevDayPx: string,
  genesis: { userBalances: object, existingTokenBalances: object },
  deployer: string,
  deployGas: number,
  deployTime: number,
  seededUsdc: string,
  nonCirculatingUserBalances: object,
  futureEmissions: object
}
```

**Example Request:**
```json
{
  "type": "tokenDetails",
  "tokenId": "0x1234567890abcdef..."
}
```

**Example Response:**
```json
{
  "name": "CUSTOM_TOKEN",
  "maxSupply": "1000000.00",
  "totalSupply": "500000.00",
  "circulatingSupply": "400000.00",
  "szDecimals": 18,
  "weiDecimals": 18,
  "midPx": "10.50",
  "markPx": "10.55",
  "prevDayPx": "9.80",
  "genesis": {
    "userBalances": { /* balances */ },
    "existingTokenBalances": { /* balances */ }
  },
  "deployer": "0x123abc...",
  "deployGas": 50000,
  "deployTime": 1708000000,
  "seededUsdc": "5000000.00",
  "nonCirculatingUserBalances": { /* balances */ },
  "futureEmissions": { /* emission schedule */ }
}
```

---

## Usage Notes

- **Canonical Tokens**: Only canonical tokens can be used for margin collateral
- **Token Index**: Maps to position in universe arrays; used for efficient data representation
- **EVM Contract**: Null for native tokens; contains address for EVM-deployed tokens
- **Spot Balances**: `hold` = reserved in open orders, `total` = available + hold, `entryNtl` = notional value at entry
- **Deployment Auction**: Shows current spot trading pair deployment auction status
