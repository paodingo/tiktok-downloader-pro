#!/usr/bin/env python3
"""
TikTok Downloader Pro - 激活码生成工具

用法:
    python activate.py <机器码>

示例:
    python activate.py A1B2-C3D4-E5F6-G7H8
"""

import hashlib
import sys

def generate_activation_code(machine_code: str) -> str:
    """
    根据机器码生成激活码

    算法:
    1. 移除机器码中的连字符
    2. 使用 SHA256 哈希 (机器码 + "TIKTOK_PRO_2024")
    3. 取前8位字符，转换为大写
    4. 加上 "TP-" 前缀
    """
    # 移除连字符
    clean_code = machine_code.replace('-', '').replace(' ', '').upper()

    if len(clean_code) < 8:
        raise ValueError("机器码格式不正确")

    # 创建 SHA256 哈希
    hasher = hashlib.sha256()
    hasher.update(clean_code.encode('utf-8'))
    hasher.update(b"TIKTOK_PRO_2024")
    hash_result = hasher.hexdigest()

    # 取前8位并添加前缀
    activation_code = f"TP-{hash_result[:8].upper()}"

    return activation_code


def main():
    if len(sys.argv) < 2:
        print("TikTok Downloader Pro - 激活码生成工具")
        print()
        print("用法:")
        print("    python activate.py <机器码>")
        print()
        print("示例:")
        print("    python activate.py A1B2-C3D4-E5F6-G7H8")
        print()
        print("请输入机器码:")
        machine_code = input().strip()

        if not machine_code:
            print("错误: 请输入机器码")
            sys.exit(1)
    else:
        machine_code = sys.argv[1]

    try:
        activation_code = generate_activation_code(machine_code)
        print(f"机器码: {machine_code}")
        print(f"激活码: {activation_code}")
        print()
        print("请将激活码复制到软件中进行激活。")
    except Exception as e:
        print(f"错误: {e}")
        sys.exit(1)


if __name__ == "__main__":
    main()