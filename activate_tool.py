#!/usr/bin/env python3
"""
TikTok Downloader Pro - 激活码生成工具 (EXE版)
"""

import hashlib
import sys

def generate_activation_code(machine_code: str) -> str:
    clean_code = machine_code.replace('-', '').replace(' ', '').upper()
    if len(clean_code) < 8:
        return "错误: 机器码格式不正确"

    hasher = hashlib.sha256()
    hasher.update(clean_code.encode('utf-8'))
    hasher.update(b"TIKTOK_PRO_2024")
    hash_result = hasher.hexdigest()

    return f"TP-{hash_result[:8].upper()}"

def main():
    print("=" * 50)
    print("  TikTok Downloader Pro - 激活码生成工具")
    print("=" * 50)
    print()

    machine_code = input("请输入机器码: ").strip()

    if not machine_code:
        print("错误: 请输入机器码")
        input("按回车键退出...")
        sys.exit(1)

    try:
        activation_code = generate_activation_code(machine_code)
        print()
        print("-" * 50)
        print(f"机器码: {machine_code}")
        print(f"激活码: {activation_code}")
        print("-" * 50)
        print()
        print("请将激活码复制到软件中进行激活。")
    except Exception as e:
        print(f"错误: {e}")

    input("按回车键退出...")

if __name__ == "__main__":
    main()