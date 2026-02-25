# 9. STAKING & DELEGATION ENDPOINTS

## Overview
Staking and delegation endpoints provide information about validator delegation, staking rewards, and delegation history.

---

## 9.1 `delegations`
**Description:** User's active delegations to validators.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"delegations"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  validator: string,
  amount: string,
  lockedUntilTimestamp: number
}>
```

**Example Request:**
```json
{
  "type": "delegations",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "validator": "0xvalidator1...",
    "amount": "10000.00",
    "lockedUntilTimestamp": 1709000000000
  },
  {
    "validator": "0xvalidator2...",
    "amount": "5000.00",
    "lockedUntilTimestamp": 1710000000000
  }
]
```

---

## 9.2 `delegatorSummary`
**Description:** Summary of user's staking activity and pending withdrawals.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"delegatorSummary"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  delegated: string,
  undelegated: string,
  totalPendingWithdrawal: string,
  nPendingWithdrawals: number
}
```

**Example Request:**
```json
{
  "type": "delegatorSummary",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "delegated": "15000.00",
  "undelegated": "5000.00",
  "totalPendingWithdrawal": "2000.00",
  "nPendingWithdrawals": 2
}
```

---

## 9.3 `delegatorHistory`
**Description:** Historical delegation and undelegation events.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"delegatorHistory"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  time: number,
  hash: string,
  delta: {
    validator: string,
    amount: string,
    action: "delegate" | "undelegate",
    blockNumber?: number
  }
}>
```

**Example Request:**
```json
{
  "type": "delegatorHistory",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "time": 1708000000000,
    "hash": "0xabc123...",
    "delta": {
      "validator": "0xvalidator1...",
      "amount": "10000.00",
      "action": "delegate",
      "blockNumber": 12345000
    }
  },
  {
    "time": 1708100000000,
    "hash": "0xdef456...",
    "delta": {
      "validator": "0xvalidator2...",
      "amount": "5000.00",
      "action": "delegate",
      "blockNumber": 12400000
    }
  },
  {
    "time": 1708500000000,
    "hash": "0x123def...",
    "delta": {
      "validator": "0xvalidator2...",
      "amount": "5000.00",
      "action": "undelegate",
      "blockNumber": 12600000
    }
  }
]
```

---

## 9.4 `delegatorRewards`
**Description:** Historical staking rewards earned.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"delegatorRewards"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  time: number,
  source: string,
  totalAmount: string
}>
```

**Reward Sources:** `voting_rewards`, `validator_rewards`, `treasury_rewards`, etc.

**Example Request:**
```json
{
  "type": "delegatorRewards",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "time": 1708003600000,
    "source": "voting_rewards",
    "totalAmount": "50.00"
  },
  {
    "time": 1708090000000,
    "source": "voting_rewards",
    "totalAmount": "50.50"
  },
  {
    "time": 1708176400000,
    "source": "validator_rewards",
    "totalAmount": "75.25"
  },
  {
    "time": 1708262800000,
    "source": "voting_rewards",
    "totalAmount": "51.00"
  }
]
```

---

## Usage Notes

### Delegations
- **Active Delegations**: Currently delegated stake (earning rewards)
- **Locked Until**: Timestamp when delegation can be withdrawn
- **Multiple Validators**: Can delegate to multiple validators simultaneously
- **Earning Rewards**: Delegated stake earns voting and validator rewards

### Delegator Summary
- **Delegated**: Total active delegated stake earning rewards
- **Undelegated**: Stake in process of withdrawal (cooldown period)
- **Pending Withdrawal**: Total stake awaiting final withdrawal
- **Pending Withdrawal Count**: Number of separate withdrawal requests pending

### History Tracking
- **Delegate Action**: Increases delegated amount to validator
- **Undelegate Action**: Initiates withdrawal; starts cooldown period
- **Block Number**: Can track finality and confirmation
- **Hash**: Transaction hash for on-chain verification

### Rewards
- **Voting Rewards**: Earned by delegators for participating in governance
- **Validator Rewards**: Additional rewards based on validator performance
- **Automatic Compounding**: Rewards can be re-delegated to earn more
- **Tax Implications**: Track all reward history for tax reporting

### Staking Timeline
```
Delegate → Earning Rewards → Undelegate → Cooldown Period → Withdrawal Available → Claim
```
