# 10. BORROW/LEND ENDPOINTS

## Overview
Borrow/Lend endpoints provide access to cross-collateral borrowing, lending positions, rates, and protocol health metrics.

---

## 10.1 `borrowLendUserState`
**Description:** User's borrow/lend positions and account health.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"borrowLendUserState"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  userHealth: {
    health: number,
    healthFactor: string,
    riskLevel: "safe" | "warning" | "danger"
  },
  positions: Record<string, {
    token: string,
    tokenIndex: number,
    borrowedAmount: string,
    suppliedAmount: string,
    borrowValue: string,
    supplyValue: string,
    borrowApy: string,
    supplyApy: string,
    ltv: string
  }>
}
```

**Example Request:**
```json
{
  "type": "borrowLendUserState",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "userHealth": {
    "health": 1.5,
    "healthFactor": "1.5",
    "riskLevel": "safe"
  },
  "positions": {
    "0": {
      "token": "USDC",
      "tokenIndex": 0,
      "borrowedAmount": "5000.00",
      "suppliedAmount": "20000.00",
      "borrowValue": "5000.00",
      "supplyValue": "20000.00",
      "borrowApy": "0.08",
      "supplyApy": "0.03",
      "ltv": "0.25"
    },
    "1": {
      "token": "ETH",
      "tokenIndex": 1,
      "borrowedAmount": "0.0",
      "suppliedAmount": "5.0",
      "borrowValue": "0.00",
      "supplyValue": "11750.00",
      "borrowApy": "0.0",
      "supplyApy": "0.04",
      "ltv": "0.0"
    }
  }
}
```

---

## 10.2 `borrowLendReserveState`
**Description:** Reserve state for a specific token (protocol-level data).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"borrowLendReserveState"` | Yes |
| `token` | `number` (token index) | Yes |

**Response Struct:**
```typescript
{
  token: string,
  tokenIndex: number,
  totalBorrowed: string,
  totalSupplied: string,
  borrowApy: string,
  supplyApy: string,
  utilizationRate: string,
  ltv: string,
  liquidationThreshold: string,
  reserve: {
    totalReserves: string,
    reserveFactor: string
  }
}
```

**Example Request:**
```json
{
  "type": "borrowLendReserveState",
  "token": 0
}
```

**Example Response:**
```json
{
  "token": "USDC",
  "tokenIndex": 0,
  "totalBorrowed": "500000.00",
  "totalSupplied": "2000000.00",
  "borrowApy": "0.08",
  "supplyApy": "0.03",
  "utilizationRate": "0.25",
  "ltv": "0.75",
  "liquidationThreshold": "0.80",
  "reserve": {
    "totalReserves": "50000.00",
    "reserveFactor": "0.10"
  }
}
```

---

## 10.3 `allBorrowLendReserveStates`
**Description:** Reserve states for ALL tokens in the borrow/lend market.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"allBorrowLendReserveStates"` | Yes |

**Response:** Array of `[tokenIndex, reserveState]` pairs.

**Example Request:**
```json
{
  "type": "allBorrowLendReserveStates"
}
```

**Example Response:**
```json
[
  [
    0,
    {
      "token": "USDC",
      "tokenIndex": 0,
      "totalBorrowed": "500000.00",
      "totalSupplied": "2000000.00",
      "borrowApy": "0.08",
      "supplyApy": "0.03",
      "utilizationRate": "0.25",
      "ltv": "0.75",
      "liquidationThreshold": "0.80",
      "reserve": {
        "totalReserves": "50000.00",
        "reserveFactor": "0.10"
      }
    }
  ],
  [
    1,
    {
      "token": "ETH",
      "tokenIndex": 1,
      "totalBorrowed": "100.00",
      "totalSupplied": "1000.00",
      "borrowApy": "0.06",
      "supplyApy": "0.02",
      "utilizationRate": "0.10",
      "ltv": "0.70",
      "liquidationThreshold": "0.75",
      "reserve": {
        "totalReserves": "10.00",
        "reserveFactor": "0.10"
      }
    }
  ]
]
```

---

## 10.4 `alignedQuoteTokenInfo`
**Description:** Info for aligned quote tokens (HIP-1 tokens registered as HIP-3 collateral).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"alignedQuoteTokenInfo"` | Yes |
| `token` | `number` (token index) | Yes |

**Response Struct:**
```typescript
{
  token: string,
  tokenIndex: number,
  isAligned: boolean,
  supply: string,
  dailyAmountOwed: string,
  dailyRate: string,
  predictedRate: string
} | null
```

Returns `null` if the token has not been registered as an aligned quote asset.

**Example Request:**
```json
{
  "type": "alignedQuoteTokenInfo",
  "token": 0
}
```

**Example Response:**
```json
{
  "token": "USDC",
  "tokenIndex": 0,
  "isAligned": true,
  "supply": "5000000.00",
  "dailyAmountOwed": "1000.00",
  "dailyRate": "0.0002",
  "predictedRate": "0.00025"
}
```

**Example Response (Not Aligned):**
```json
null
```

---

## Usage Notes

### User Health
- **Health Factor**: (Total Supply Value × LTV) / Total Borrow Value
  - `> 1.0` = Safe, can borrow more
  - `1.0 - 1.25` = Warning, close to liquidation
  - `< 1.0` = Liquidation risk
- **Risk Levels**: safe (> 1.5), warning (1.0-1.5), danger (< 1.0)

### APY (Annual Percentage Yield)
- **Borrow APY**: Cost of borrowing; increases with utilization
- **Supply APY**: Earned on supplied collateral; increases with demand
- **Net APY**: Supply APY - (Borrow APY × Borrowed/Supplied) for users with both positions

### LTV (Loan-to-Value)
- **LTV Ratio**: Maximum borrow as % of collateral
- **Per-Token LTV**: Different collateral types have different max LTV
- **Liquidation Threshold**: If health drops below this, account can be liquidated

### Utilization Rate
- **Formula**: Total Borrowed / Total Supplied
- **Impact**: High utilization → Higher APYs for both borrowers and suppliers
- **Efficiency**: Optimal range typically 70-80%

### Reserve System
- **Reserve Factor**: Percentage of interest paid to protocol reserves
- **Total Reserves**: Accumulated protocol reserves for insurance
- **Risk Mitigation**: Protects protocol from bad debt

### Aligned Quote Tokens (HIP-1)
- **Aligned Tokens**: Registered as collateral for builder-deployed perp DEXes
- **Daily Amount Owed**: Interest/fees accruing daily
- **Predictable Rate**: Forecasted rate for future periods
- **Integration**: Bridges spot and perp collateral systems
