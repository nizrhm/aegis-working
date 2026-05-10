# 🛡️ Aegis Messenger
**Post-Quantum Secure | Hyper-Efficient | Unhackable**

![Security](https://img.shields.io/badge/Security-Post--Quantum-blueviolet?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-Android-green?style=for-the-badge)
![Tech](https://img.shields.io/badge/Tech-Rust%20%2B%20Kotlin-orange?style=for-the-badge)

Aegis is the next generation of secure messaging, built from the ground up to survive the quantum computing era. Unlike traditional messengers, Aegis uses **P2P Hybrid architectures** to ensure zero-cost infrastructure and absolute user privacy.

---

## 🚀 Key Features

### 🔐 Unhackable Security
- **Post-Quantum Ratchet (SPQR):** Uses ML-KEM-1024 for a sparse, quantum-resistant message ratchet.
- **Hardware-Backed:** All root secrets are stored in the **Android StrongBox / TEE**, ensuring keys never leave the hardware.
- **Memory Safety:** The core cryptographic engine is written in **Rust** to eliminate memory-related vulnerabilities.

### 💸 Ultra-Efficient Infrastructure
- **Zero-Cost Onboarding:** Uses **Flash Calls** and **Self-SMS Gateways** for free identity verification in India.
- **P2P Direct Sync:** Large media and calls are handled via **UDP Holepunching**, bypassing expensive central servers.
- **Blind Mailbox:** Our servers never store history—messages are delivered and deleted instantly.

### ✨ Visual Excellence
- **Glassmorphic UI:** A modern, translucent interface built with **Jetpack Compose**.
- **Premium Typography:** Styled with **Inter Tight** for a state-of-the-art feel.

---

## 🛠️ Architecture

Aegis is split into two main components:
1.  **`aegis-core` (Rust):** The cryptographic heart handling SPQR, Key Exchange, and P2P Networking.
2.  **`aegis-android` (Kotlin):** The premium UI shell and Hardware Security Provider.

---

## 📜 Development Record
For a detailed look at the project's roadmap and design decisions, see [IMPLEMENTATION_PLAN.txt](./IMPLEMENTATION_PLAN.txt).

---

## ⚖️ Compliance
Aegis is designed with **Indian IT Rules 2021** in mind, utilizing a **Local-Only Hash Matching** system to balance mandatory traceability with 100% end-to-end encryption.
