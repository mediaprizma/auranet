package com.auranet.app

import android.os.Bundle
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import com.auranet.app.databinding.ActivityChatBinding

class ChatActivity : AppCompatActivity() {

    private lateinit var binding: ActivityChatBinding

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityChatBinding.inflate(layoutInflater)
        setContentView(binding.root)

        binding.btnSendMsg.setOnClickListener {
            val text = binding.etMessage.text.toString().trim()
            if (text.isNotEmpty()) {
                val tv = TextView(this).apply {
                    this.text = "You: $text"
                    setPadding(8, 8, 8, 8)
                }
                binding.chatMessagesLayout.addView(tv)
                binding.etMessage.setText("")
            }
        }
    }
}
