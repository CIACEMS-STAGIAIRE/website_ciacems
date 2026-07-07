import { IsString, IsNotEmpty, IsOptional, IsNumber, IsBoolean, IsInt, IsArray } from 'class-validator';

export class CreateOffreDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsNumber()
  @IsNotEmpty()
  prix: number;

  @IsString()
  @IsOptional()
  description?: string;

  @IsInt()
  @IsOptional()
  pagesMax?: number;

  @IsBoolean()
  @IsOptional()
  designPerso?: boolean;

  @IsBoolean()
  @IsOptional()
  responsive?: boolean;

  @IsBoolean()
  @IsOptional()
  ecommerce?: boolean;

  @IsBoolean()
  @IsOptional()
  cms?: boolean;

  @IsBoolean()
  @IsOptional()
  animations?: boolean;

  @IsArray()
  @IsOptional()
  @IsInt({ each: true })
  optionIds?: number[];
}

