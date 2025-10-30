# Token Escrow

Time-locked escrow system for secure token transfers with conditional releases.

## Features
- Initialize escrow with custom unlock conditions
- Deposit tokens securely
- Time-based unlock mechanism
- Automatic transfer upon condition fulfillment

## Escrow Conditions
- **Type**: Time-lock
- **Duration**: 60 seconds (configurable)
- **Automatic Release**: Yes, after unlock time

## Deployment Information

### Escrow Address
GdeELHaqpRPKrPmqZnDxyp87KAQ5H2E3rFiR37BYgKv2

### Completion Transaction Hash
2Kh9bQpM2cSm1PAkaRe2JSTbHNRFXi6m6JfkaCjGrUA8iMW7LWeVvE6pmyhUhLerqoAguw1fVcy96NprjmKj3UER
8sPT337yzfmYKd4ewFUh6JPzT2S33YTzUkcLA5woZzKCv9rbNJLygX1dqjEJEtxG94hVr7vx6i4cDkPsdx9CkQh
xKEXQU4sXjpmjNG9nH18ZCQocFyeFLxMYgoXZdK4eraCca1fmhkBJ8fWAyViy7awRGPR4tPGXFHC9vzFPMkhmgH

## Terminal
```
Deploying cluster: http://127.0.0.1:8899
Upgrade authority: /root/.config/solana/id.json
Deploying program "token_escrow"...
Program path: /workspace/turbine/task 02/token_escrow/target/deploy/token_escrow.so...
Program Id: FEvA7bXmCGTHigU57SqTau4EdUMUnQrKzuuDbTdcMWME

Signature: 5T69qvMYcB3cKhYUbSpkqeZ1TgLc1AxPCjhvXBKmcknR4ur7w3UQ3RBvE4ysSNMYSZ6kTgAjLMeRmkyKQ53VxuCX

Deploy success

Found a 'test' script in the Anchor.toml. Running it as a test suite!

Running test suite: "/workspace/turbine/task 02/token_escrow/Anchor.toml"

yarn run v1.22.22
$ '/workspace/turbine/task 02/token_escrow/node_modules/.bin/ts-mocha' -p ./tsconfig.json -t 1000000 'tests/**/*.ts'


  token_escrow

===========================================
🔧 SETUP COMPLETE
===========================================
Mint: Dxzhs2aXPrhHYvWXVdguYEsaJ5gjGNmEFv9WWg6uGL9o
Depositor: 2ozv2WLvmfW5GjSUPWrtpJtVRjnB2agQFk2hLxE4vZtF
Recipient: HRBZkR2EpuLeEyGuP5VfjQCApYPxk75ZThaxcHyLJGbC
===========================================


===========================================
📋 ESCROW INITIALIZED
===========================================
Escrow Address: GdeELHaqpRPKrPmqZnDxyp87KAQ5H2E3rFiR37BYgKv2
Unlock Condition: Time-lock (30 seconds)
Transaction Hash: 2Kh9bQpM2cSm1PAkaRe2JSTbHNRFXi6m6JfkaCjGrUA8iMW7LWeVvE6pmyhUhLerqoAguw1fVcy96NprjmKj3UER
===========================================

    ✔ Initialize Escrow with Time-Lock Condition (479ms)

===========================================
💰 TOKENS DEPOSITED TO ESCROW
===========================================
Amount: 2000 tokens
Transaction Hash: 8sPT337yzfmYKd4ewFUh6JPzT2S33YTzUkcLA5woZzKCv9rbNJLygX1dqjEJEtxG94hVr7vx6i4cDkPsdx9CkQh
===========================================

    ✔ Deposit Tokens to Escrow (458ms)

⏳ Waiting for time-lock condition (35 seconds)...


===========================================
✅ ESCROW COMPLETED!
===========================================
Tokens Released to Recipient
Transaction Hash: xKEXQU4sXjpmjNG9nH18ZCQocFyeFLxMYgoXZdK4eraCca1fmhkBJ8fWAyViy7awRGPR4tPGXFHC9vzFPMkhmgH
===========================================

    ✔ Wait for unlock condition and Complete Escrow (35693ms)


  3 passing (39s)

Done in 44.26s.
```

## Screenshots
![[Screenshot from 2025-10-30 22-55-14.png]]

![[Screenshot from 2025-10-30 22-55-36.png]]

![[Screenshot from 2025-10-30 22-55-55.png]]

## How It Works
1. Depositor creates escrow with recipient and unlock time
2. Depositor sends tokens to escrow
3. Tokens are locked until condition is met
4. Recipient can claim tokens after unlock time