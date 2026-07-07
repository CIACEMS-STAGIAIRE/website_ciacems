import { IsString, IsNotEmpty, IsNumber } from 'class-validator';

export class CreateOptionDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsString()
  @IsNotEmpty()
  description: string;

  @IsNumber()
  @IsNotEmpty()
  prix: number;
}

