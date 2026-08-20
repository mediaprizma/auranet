package com.auranet.app

import android.content.Intent
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity
import com.auranet.app.databinding.ActivityMainBinding
import com.humanity.ledger.shared.HumanityWalletNode

class MainActivity : AppCompatActivity() {

    private lateinit var binding: ActivityMainBinding
    private val walletNode = HumanityWalletNode(ByteArray(32) { it.toByte() })
    private var balance = 1250.00

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        binding.tvAddress.text = "0x${walletNode.getFormattedAddress()}"
        updateBalanceText()

        binding.btnReceive.setOnClickListener {
            balance += 100.00
            updateBalanceText()
        }

        binding.btnSend.setOnClickListener {
            balance -= 100.00
            updateBalanceText()
        }

        binding.btnToggleChat.setOnClickListener {
            val intent = Intent(this, ChatActivity::class.java)
            startActivity(intent)
        }
    }

    private fun updateBalanceText() {
        binding.tvBalance.text = "%.2f ANET".format(balance)
    }
}